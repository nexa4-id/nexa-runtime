use crate::compiler::Instruction;
use crate::value::Value;
use crate::worker::{TaskHandle, WorkerError, WorkerPool};
use std::collections::HashMap;
use std::sync::Arc;

mod memory;
mod numeric;
pub use memory::MemoryProfile;
mod trace;
#[cfg(all(nexa_native, target_arch = "x86_64"))]
pub use machine::coff;
#[cfg(all(nexa_native, target_arch = "x86_64"))]
mod machine;

#[derive(Default)]
struct Tasks {
    capture_reply: bool,
    reply: Option<serde_json::Value>,
    profile: Option<MemoryProfile>,
    next: usize,
    pending: HashMap<usize, TaskHandle<Value>>,
}
impl Tasks {
    // Older identifiers can still be held in suspended callers. Newer ones
    // cannot escape to them before return. JSON and closure environments
    // never contain transferable task handles.
    fn sweep(
        &mut self,
        floor: usize,
        young: usize,
        major: bool,
        stack: &[Value],
        locals: &[Value],
    ) {
        // Ignore suspended parents and older generations when tracing a nursery.
        let start = if major { floor } else { young };
        let live: std::collections::HashSet<_> = stack
            .iter()
            .chain(locals)
            .filter_map(|v| match v {
                Value::Task(id) if *id >= start && self.pending.contains_key(id) => Some(*id),
                _ => None,
            })
            .collect();
        let before = self.pending.len();
        // Allocation IDs partition the nursery without moving handles. A
        // minor pass touches only recent IDs. Suspended parents retain their roots.
        let mut promoted = 0;
        if major || self.next - young > self.pending.capacity() {
            self.pending.retain(|id, _| {
                let keep = *id < start || live.contains(id);
                if keep && *id >= young {
                    promoted += 1;
                }
                keep
            });
        } else {
            for id in young..self.next {
                if !live.contains(&id) {
                    self.pending.remove(&id);
                } else if self.pending.contains_key(&id) {
                    promoted += 1;
                }
            }
        }
        if major
            && self.pending.capacity() > 256
            && self.pending.len() < self.pending.capacity() / 4
        {
            self.pending.shrink_to(self.pending.len().max(64));
        }
        if let Some(p) = &mut self.profile {
            if major {
                p.major_collections += 1;
            } else {
                p.minor_collections += 1;
            }
            p.promoted_tasks += promoted;
            p.task_sweeps += 1;
            p.reclaimed_tasks += before - self.pending.len();
        }
    }
    // Only the returned handle escapes a completed function frame. Older IDs
    // can still be held by callers, including in their suspended operand stacks.
    fn finish_call(&mut self, floor: usize, result: &Value) {
        if self.next == floor || self.pending.is_empty() {
            return;
        }
        let keep = match result {
            Value::Task(id) => Some(*id),
            _ => None,
        };
        let before = self.pending.len();
        if self.next - floor <= self.pending.len() {
            for id in floor..self.next {
                if Some(id) != keep {
                    self.pending.remove(&id);
                }
            }
        } else {
            self.pending
                .retain(|id, _| *id < floor || Some(*id) == keep);
        }
        if let Some(p) = &mut self.profile {
            p.task_sweeps += 1;
            p.reclaimed_tasks += before - self.pending.len();
        }
    }
    // Never recycle identifiers: aliases of consumed handles must stay invalid.
    fn insert(&mut self, handle: TaskHandle<Value>) -> Result<usize, String> {
        let id = self.next;
        self.next = id.checked_add(1).ok_or("task identifier overflow")?;
        self.pending.insert(id, handle);
        if let Some(p) = &mut self.profile {
            p.peak_pending = p.peak_pending.max(self.pending.len());
        }
        Ok(id)
    }
}

struct Function {
    arity: usize,
    code: Vec<Instruction>,
    native: trace::Specializations,
}
impl Function {
    fn new(arity: usize, code: Vec<Instruction>) -> Self {
        Self {
            arity,
            code,
            native: Default::default(),
        }
    }
}
pub type BreakHandler = fn(usize, &[(String, String)]) -> Result<(), String>;
/// Immutable bytecode shared by server requests. Each run owns its input.
pub struct PreparedProgram {
    entries: Arc<HashMap<String, Function>>,
}
impl PreparedProgram {
    pub fn new(code: Vec<Instruction>) -> Result<Self, String> {
        let mut entries = HashMap::new();
        for op in code {
            if let Instruction::DefineFunction(name, params, body) = op {
                if name == "input"
                    || name == "json_parse"
                    || entries
                        .insert(name.clone(), Function::new(params.len(), body))
                        .is_some()
                {
                    return Err(format!("duplicate function '{name}'"));
                }
            }
        }
        Ok(Self {
            entries: Arc::new(entries),
        })
    }
}
struct Functions {
    on_break: Option<BreakHandler>,
    entries: Arc<HashMap<String, Function>>,
    input: Option<Result<Value, String>>,
    jit: Option<Arc<trace::Engine>>,
}
#[derive(Debug, Default, Clone, Copy)]
pub struct JitStats {
    pub compiled: usize,
    pub functions: usize,
    pub floats: usize,
    pub simd_pairs: usize,
    pub vector_loops: usize,
    pub disk_hits: usize,
    pub disk_writes: usize,
    pub disk_rejects: usize,
    pub hits: usize,
    pub completed: usize,
    pub bailouts: usize,
    pub fallback: usize,
}
pub struct Vm {
    profile: Option<MemoryProfile>,
    pool: WorkerPool,
    jit: Option<Arc<trace::Engine>>,
    output: Vec<String>,
}
impl Vm {
    pub fn new(workers: usize) -> Result<Self, WorkerError> {
        Ok(Self {
            pool: WorkerPool::for_vm(workers)?,
            profile: None,
            jit: None,
            output: Vec::new(),
        })
    }
    pub fn with_jit(workers: usize) -> Result<Self, WorkerError> {
        Self::with_jit_options(workers, None, true)
    }
    pub fn with_jit_cache(
        workers: usize,
        path: impl Into<std::path::PathBuf>,
    ) -> Result<Self, WorkerError> {
        Self::with_jit_options(workers, Some(path.into()), true)
    }
    pub fn with_jit_options(
        workers: usize,
        cache: Option<std::path::PathBuf>,
        simd: bool,
    ) -> Result<Self, WorkerError> {
        let mut vm = Self::new(workers)?;
        let mut engine = cache.map(trace::Engine::persistent).unwrap_or_default();
        engine.simd = simd;
        vm.jit = Some(Arc::new(engine));
        Ok(vm)
    }
    pub fn enable_profile(&mut self) {
        self.profile = Some(MemoryProfile::default());
    }
    pub fn take_profile(&mut self) -> Option<MemoryProfile> {
        self.profile.take()
    }
    pub fn jit_stats(&self) -> JitStats {
        self.jit
            .as_ref()
            .map(|engine| engine.stats())
            .unwrap_or_default()
    }
    pub fn run(&mut self, code: &[Instruction]) -> Result<&[String], String> {
        self.run_input(code, "null")
    }
    pub fn run_input(&mut self, code: &[Instruction], input: &str) -> Result<&[String], String> {
        self.run_with_breaks(code, input, None)
    }
    pub fn run_with_breaks(
        &mut self,
        code: &[Instruction],
        input: &str,
        on_break: Option<BreakHandler>,
    ) -> Result<&[String], String> {
        self.output.clear();
        let mut functions = HashMap::new();
        functions.insert(
            "input".into(),
            Function::new(
                0,
                vec![
                    Instruction::Text(input.into()),
                    Instruction::Call("json_parse".into(), 1),
                ],
            ),
        );
        for instruction in code {
            if let Instruction::DefineFunction(name, params, body) = instruction {
                if functions
                    .insert(name.clone(), Function::new(params.len(), body.clone()))
                    .is_some()
                {
                    return Err(format!("duplicate function '{name}'"));
                }
            }
        }
        let functions = Arc::new(Functions {
            on_break,
            entries: Arc::new(functions),
            input: None,
            jit: self.jit.clone(),
        });
        self.run_functions(functions)
    }
    pub fn run_json(
        &mut self,
        program: &PreparedProgram,
        input: serde_json::Value,
    ) -> Result<&[String], String> {
        self.output.clear();
        self.run_functions(Self::request(program, input))
    }
    fn request(program: &PreparedProgram, input: serde_json::Value) -> Arc<Functions> {
        Arc::new(Functions {
            entries: program.entries.clone(),
            input: Some(Value::decode(input)),
            on_break: None,
            jit: None,
        })
    }
    /// Execute a REST handler expecting exactly one JSON result. String
    /// replies remain supported when a handler constructs JSON manually.
    pub fn run_json_reply(
        &mut self,
        program: &PreparedProgram,
        input: serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        self.output.clear();
        let direct = self.execute_main(Self::request(program, input), true)?;
        match (direct, self.output.as_slice()) {
            (Some(data), []) => Ok(data),
            (None, [line]) => serde_json::from_str(line).map_err(|e| e.to_string()),
            _ => Err("expected exactly one JSON response".into()),
        }
    }
    fn run_functions(&mut self, functions: Arc<Functions>) -> Result<&[String], String> {
        self.execute_main(functions, false)?;
        Ok(&self.output)
    }
    fn execute_main(
        &mut self,
        functions: Arc<Functions>,
        capture_reply: bool,
    ) -> Result<Option<serde_json::Value>, String> {
        let main = functions
            .entries
            .get("main")
            .ok_or("missing main function")?;
        if main.arity != 0 {
            return Err("main function must not take parameters".into());
        }
        let (mut tasks, mut stack) = (Tasks::default(), Vec::new());
        tasks.capture_reply = capture_reply;
        tasks.profile = self.profile.take();
        let outcome = Self::execute(
            &main.code,
            &mut stack,
            &mut Vec::new(),
            &mut tasks,
            Some(&self.pool),
            &functions,
            &mut self.output,
        );
        self.profile = tasks.profile.take();
        outcome?;
        Ok(tasks.reply)
    }
    fn execute(
        code: &[Instruction],
        stack: &mut Vec<Value>,
        locals: &mut Vec<Value>,
        tasks: &mut Tasks,
        pool: Option<&WorkerPool>,
        functions: &Arc<Functions>,
        output: &mut Vec<String>,
    ) -> Result<(), String> {
        // Sibling calls can reuse capacity. Recursive calls own separate buffers.
        let (mut frame, mut result) = (Vec::new(), Vec::new());
        let mut pc = 0;
        let mut offset = None;
        let mut bindings = HashMap::new();
        let mut back_edge = usize::MAX;
        let mut visits = 0u8;
        let mut heap = memory::Generations::default();
        let mut loop_cache = trace::LoopCache::default();
        let direct_fields = tasks.profile.is_none() && !functions.entries.contains_key("get");
        let floor = tasks.next;
        let mut checkpoint = floor;
        let mut last_major = floor;
        while pc < code.len() {
            if tasks.next - checkpoint >= 64 {
                let major = tasks.next - last_major >= 512;
                if !tasks.pending.is_empty() {
                    tasks.sweep(floor, checkpoint, major, stack, locals);
                }
                if major {
                    last_major = tasks.next;
                }
                checkpoint = tasks.next;
            }
            if let (Some(p), Some(v)) = (&mut tasks.profile, stack.last()) {
                p.observe(v);
            }
            match &code[pc] {
                Instruction::Float(n) => stack.push(Value::Float(*n)),
                Instruction::Neg => {
                    let v = stack.pop().ok_or("missing operand")?;
                    stack.push(Value::Int(0).binary(&Instruction::Sub, v)?);
                }
                Instruction::Array(count) => {
                    let start = stack
                        .len()
                        .checked_sub(*count)
                        .ok_or("missing array items")?;
                    let items = stack
                        .drain(start..)
                        .map(Value::json)
                        .collect::<Result<Vec<_>, _>>()?;
                    stack.push(Value::Data(serde_json::Value::Array(items).into()));
                }
                Instruction::Const(value) => stack.push(Value::Int(*value)),
                Instruction::Text(s) => stack.push(Value::Text(s.as_str().into())),
                Instruction::Bool(b) => stack.push(Value::Bool(*b)),
                Instruction::Breakpoint(line, names) => {
                    // Never block a worker thread waiting for interactive input.
                    if let (Some(callback), Some(_)) = (functions.on_break, pool) {
                        let values: Vec<_> = names
                            .iter()
                            .zip(locals.iter())
                            .map(|(name, value)| {
                                let text = match value {
                                    Value::Closure(..) => "<closure>".into(),
                                    Value::Task(_) | Value::UnavailableTask => "<task>".into(),
                                    Value::Text(s) => format!("{s:?}"),
                                    other => other.clone().render().unwrap_or_default(),
                                };
                                (name.clone(), text)
                            })
                            .collect();
                        callback(*line, &values)?;
                    }
                }
                Instruction::Offset(pos) => offset = Some(*pos),
                Instruction::Check {
                    expected,
                    parameter,
                    label,
                } => {
                    let value = match parameter {
                        Some(i) => locals.get(*i),
                        None => stack.last(),
                    }
                    .ok_or("missing value for type check")?;
                    expected.guard(value, &mut bindings, parameter.is_some(), label)?;
                }
                Instruction::Load(slot) => {
                    if let Some(next) = numeric::step(code, pc, locals) {
                        pc = next;
                        continue;
                    }
                    // Borrow the literal field name directly. Leave misses to the
                    // ordinary call path for the same validation and diagnostics.
                    if direct_fields {
                        if let [Instruction::Text(key), Instruction::Call(name, 2), ..] =
                            &code[pc + 1..]
                        {
                            if name == "get" {
                                if let Some(Value::Data(data)) = locals.get(*slot) {
                                    if let Some(item) = data.get(key.as_str()) {
                                        stack.push(Value::decode(item.clone())?);
                                        pc += 3;
                                        continue;
                                    }
                                }
                            }
                        }
                    }
                    let v = locals.get_mut(*slot).ok_or("invalid local slot")?;
                    if matches!(v, Value::Data(_) | Value::Text(_) | Value::Closure(..))
                        && memory::last_use(code, pc, *slot)
                    {
                        if let Some(p) = &mut tasks.profile {
                            p.early_releases += 1;
                        }
                        stack.push(std::mem::replace(v, Value::Int(0)));
                    } else {
                        stack.push(v.clone());
                    }
                }
                Instruction::Store(slot) | Instruction::Reassign(slot) => {
                    let value = stack.pop().ok_or("stack underflow")?;
                    if *slot >= locals.len() {
                        locals.resize(slot + 1, Value::Int(0));
                    }
                    let due = heap.store(*slot, &value);
                    locals[*slot] = value;
                    if due {
                        heap.collect(code, pc + 1, locals, tasks.profile.as_mut());
                    }
                }
                Instruction::Add
                | Instruction::Sub
                | Instruction::Mul
                | Instruction::Div
                | Instruction::Eq
                | Instruction::Ne
                | Instruction::Lt
                | Instruction::Le
                | Instruction::Gt
                | Instruction::Ge => {
                    let right = stack.pop().ok_or("stack underflow")?;
                    let left = stack.pop().ok_or("stack underflow")?;
                    let value =
                        left.binary(&code[pc], right)
                            .map_err(|err| match offset.take() {
                                Some(pos) => format!("{err} at offset {pos}"),
                                None => err,
                            })?;
                    stack.push(value);
                }
                Instruction::Print => {
                    let value = stack.pop().ok_or("stack underflow")?;
                    match value {
                        Value::Data(d) if tasks.capture_reply && tasks.reply.is_none() => {
                            tasks.reply = Some(Arc::unwrap_or_clone(d))
                        }
                        other => output.push(other.render()?),
                    }
                }
                Instruction::Pop => {
                    stack.pop().ok_or("stack underflow")?;
                }
                Instruction::Jump(target) => {
                    if *target < pc {
                        if heap.back_edge() {
                            heap.collect(code, *target, locals, tasks.profile.as_mut());
                        }
                        if back_edge != pc {
                            back_edge = pc;
                            visits = 0;
                        }
                        visits = visits.saturating_add(1);
                        if visits == 16 || (visits == 1 && loop_cache.ready(pc)) {
                            if let Some(exit) = trace::run(
                                code,
                                *target,
                                pc,
                                locals,
                                functions.jit.as_deref(),
                                &mut loop_cache,
                            ) {
                                pc = exit;
                                continue;
                            }
                        }
                    }
                    pc = *target;
                    continue;
                }
                Instruction::JumpIfFalse(target) => {
                    if !stack.pop().ok_or("stack underflow")?.condition()? {
                        pc = *target;
                        continue;
                    }
                }
                Instruction::Call(name, 1) if name == "@throw" => {
                    return Err(stack.pop().ok_or("missing exception")?.render()?);
                }
                Instruction::Call(name, 0) if name == "input" && functions.input.is_some() => {
                    stack.push(functions.input.as_ref().unwrap().clone()?);
                    pc += 1;
                    continue;
                }
                Instruction::Call(name, argc) => {
                    let Some(function) = functions.entries.get(name) else {
                        let start = stack.len().checked_sub(*argc).ok_or("missing arguments")?;
                        // Consecutive stringify + print has no observable intermediate
                        // text in REST mode. Leave the JSON value on the stack for Print.
                        if tasks.capture_reply
                            && *argc == 1
                            && matches!(name.as_str(), "std.json.stringify" | "json_stringify")
                            && matches!(stack.last(), Some(Value::Data(_)))
                            && matches!(code.get(pc + 1), Some(Instruction::Print))
                        {
                            pc += 1;
                            continue;
                        }
                        let value = crate::stdlib::consume(name, &mut stack[start..])?;
                        stack.truncate(start);
                        stack.push(value);
                        pc += 1;
                        continue;
                    };
                    if function.arity != *argc {
                        return Err(format!(
                            "function '{name}' expects {} argument(s), got {argc}",
                            function.arity
                        ));
                    }
                    let start = stack
                        .len()
                        .checked_sub(*argc)
                        .ok_or("stack underflow in function call")?;
                    if let Some(engine) = functions.jit.as_deref() {
                        if let Some(value) =
                            function
                                .native
                                .call(engine, &function.code, &stack[start..], functions)
                        {
                            stack.truncate(start);
                            stack.push(value);
                            pc += 1;
                            continue;
                        }
                    }
                    frame.extend(stack.drain(start..));
                    let call_floor = tasks.next;
                    Self::execute(
                        &function.code,
                        &mut result,
                        &mut frame,
                        tasks,
                        pool,
                        functions,
                        output,
                    )?;
                    let returned = result.pop().unwrap_or(Value::Int(0));
                    tasks.finish_call(call_floor, &returned);
                    stack.push(returned);
                    frame.clear();
                    result.clear();
                }
                Instruction::Return => return Ok(()),
                Instruction::Variant(tag) => {
                    let payload = stack.pop().ok_or("missing variant payload")?.json()?;
                    let mut fields = serde_json::Map::new();
                    fields.insert("tag".into(), serde_json::Value::String(tag.clone()));
                    fields.insert("value".into(), payload);
                    stack.push(Value::Data(Arc::new(fields.into())));
                }
                Instruction::Match(arms) => {
                    let subject = stack.pop().ok_or("missing match subject")?;
                    let (tag, payload) = match &subject {
                        Value::Text(tag) => (Some(tag.as_ref()), None),
                        Value::Data(v) => (v.get("tag").and_then(|t| t.as_str()), v.get("value")),
                        _ => (None, None),
                    };
                    let arm = arms
                        .iter()
                        .find(|a| a.tag.is_none() || a.tag.as_deref() == tag)
                        .ok_or("no matching enum variant")?;
                    if let Some((slot, ty)) = &arm.binding {
                        let item =
                            Value::decode(payload.ok_or("missing variant payload")?.clone())?;
                        ty.guard(&item, &mut HashMap::new(), false, "match payload")?;
                        frame.extend_from_slice(locals.get(..*slot).ok_or("invalid match scope")?);
                        frame.push(item);
                        Self::execute(
                            &arm.body,
                            &mut result,
                            &mut frame,
                            tasks,
                            pool,
                            functions,
                            output,
                        )?;
                        frame.clear();
                    } else {
                        if arm.tag.is_some() && !matches!(subject, Value::Text(_)) {
                            return Err("expected unit variant".into());
                        }
                        Self::execute(
                            &arm.body,
                            &mut result,
                            locals,
                            tasks,
                            pool,
                            functions,
                            output,
                        )?;
                    }
                    stack.push(result.pop().ok_or("match arm returned no value")?);
                    result.clear();
                }
                Instruction::Closure(n, arity, body) => {
                    let captured =
                        memory::capture(locals.get(..*n).ok_or("invalid capture")?, body);
                    stack.push(Value::Closure(*arity, Arc::clone(body), captured.into()));
                }
                Instruction::Invoke(slot, argc) => {
                    let Some(Value::Closure(arity, body, captures)) = locals.get(*slot) else {
                        return Err("value is not callable".into());
                    };
                    if arity != argc {
                        return Err(format!("closure expects {arity} arguments"));
                    }
                    let index = stack
                        .len()
                        .checked_sub(*argc)
                        .ok_or("missing closure arguments")?;
                    frame.extend_from_slice(captures);
                    frame.extend(stack.drain(index..));
                    Self::execute(
                        body,
                        &mut result,
                        &mut frame,
                        tasks,
                        pool,
                        functions,
                        output,
                    )?;
                    stack.push(result.pop().ok_or("missing closure result")?);
                    result.clear();
                    frame.clear();
                }
                Instruction::Catch(slot, handler) => {
                    let Some(Value::Data(outcome)) = stack.pop() else {
                        return Err("expected try outcome".into());
                    };
                    if let Some(message) = outcome.get("error").and_then(serde_json::Value::as_str)
                    {
                        frame.extend_from_slice(locals.get(..*slot).ok_or("invalid catch scope")?);
                        frame.push(Value::Text(message.into()));
                        Self::execute(
                            handler,
                            &mut result,
                            &mut frame,
                            tasks,
                            pool,
                            functions,
                            output,
                        )?;
                        stack.push(result.pop().ok_or("catch returned no value")?);
                        frame.clear();
                        result.clear();
                    } else {
                        stack.push(Value::decode(
                            outcome.get("value").ok_or("missing try value")?.clone(),
                        )?);
                    }
                }
                Instruction::Attempt(body) => {
                    let mut values = Vec::new();
                    let outcome =
                        Self::execute(body, &mut values, locals, tasks, pool, functions, output)
                            .and_then(|_| {
                                values.pop().ok_or_else(|| "missing try result".to_string())
                            })
                            .and_then(Value::json);
                    let value = match outcome {
                        Ok(v) => serde_json::json!({"ok":true,"value":v}),
                        Err(e) => serde_json::json!({"ok":false,"error":e}),
                    };
                    stack.push(Value::Data(Arc::new(value)));
                }
                Instruction::Submit(body) => {
                    // Task indices are valid only within the submitting VM's task table.
                    let captures = memory::worker_capture(locals, body);
                    let task_code = body.clone();
                    let function_table = Arc::clone(functions);
                    let job = move || {
                        let (mut task_stack, mut task_handles, mut ignored_output) =
                            (Vec::new(), Tasks::default(), Vec::new());
                        let mut task_locals = captures;
                        Self::execute(
                            &task_code,
                            &mut task_stack,
                            &mut task_locals,
                            &mut task_handles,
                            None,
                            &function_table,
                            &mut ignored_output,
                        )
                        .map_err(WorkerError::TaskFailed)?;
                        match task_stack.pop() {
                            Some(Value::Task(_) | Value::UnavailableTask) => {
                                Err(WorkerError::TaskFailed(
                                    "cannot transfer task handles between workers".into(),
                                ))
                            }
                            Some(value) => Ok(value),
                            None => Err(WorkerError::TaskFailed(
                                "worker block produced no value".into(),
                            )),
                        }
                    };
                    let handle = match pool {
                        Some(p) => p.submit_vm(job).map_err(|error| error.to_string())?,
                        None => TaskHandle::ready(job()),
                    };
                    stack.push(Value::Task(tasks.insert(handle)?));
                }
                Instruction::Wait => {
                    let raw = stack.pop().ok_or("stack underflow")?;
                    let Value::Task(index) = raw else {
                        return Err("invalid task handle".into());
                    };
                    let handle = tasks
                        .pending
                        .remove(&index)
                        .ok_or("invalid or reused task handle")?;
                    stack.push(handle.wait().map_err(|error| error.to_string())?);
                }
                Instruction::DefineFunction(..) => {}
                Instruction::Halt => break,
            }
            pc += 1;
        }
        Ok(())
    }
}
