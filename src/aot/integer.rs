// Whole-program specialization for integer values and branch-only comparisons.
#![allow(unused, non_snake_case)]
#[derive(Clone, Copy)]
struct Int(i64);
type Value = Int;
type R<T> = Result<T, &'static str>;

impl Int {
    fn condition(self) -> R<bool> {
        Ok(self.0 != 0)
    }
    fn render(self) -> R<String> {
        Ok(self.0.to_string())
    }
}
macro_rules! arithmetic {
    ($name:ident, $checked:ident) => {
        fn $name(a: Int, b: Int) -> R<Int> {
            a.0.$checked(b.0)
                .map(Int)
                .ok_or("arithmetic overflow or division by zero")
        }
    };
}
arithmetic!(Add, checked_add);
arithmetic!(Sub, checked_sub);
arithmetic!(Mul, checked_mul);
arithmetic!(Div, checked_div);
macro_rules! compare {
    ($name:ident, $op:tt) => {
        fn $name(a: Int, b: Int) -> R<Int> {
            Ok(Int(i64::from(a.0 $op b.0)))
        }
    };
}
compare!(Eq, ==);
compare!(Ne, !=);
compare!(Ge, >=);
compare!(Gt, >);
compare!(Le, <=);
compare!(Lt, <);
