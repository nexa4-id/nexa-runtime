# Nexa 0.22 alpha

## Measured VM changes

Library calls borrow arguments from the VM stack. Literal field access on a local JSON record skips allocating the field name and cloning the record reference when the built-in getter applies. Missing fields, user-defined getters and memory profiling use the full call path.

Windows x64 measurements used the same invoice source and machine for both releases. Each worker count has twelve timed process launches per release after two warmups. The harness alternates execution order and verifies 201940000 cents on each run.

| Mode | 0.21 median | 0.22 median | Elapsed time reduction |
| --- | ---: | ---: | ---: |
| VM with one worker | 56.65 ms | 41.91 ms | 26.0% |
| VM with two workers | 36.72 ms | 29.09 ms | 20.8% |

Run `python benchmarks/vm_compare.py PATH_TO_OLD_NEXA PATH_TO_NEW_NEXA` from the checkout. Raw samples go to target/vm-compare.csv. In a separate nine-sample invoice run, native execution took 17.67 ms median with compilation excluded. These results are workload-specific and should be compared within the same run.

## Native math

Try `nexa build examples/math.nx --native --output math.exe`. The native backend handles abs, sqrt, rounding, min, max, pow, sigmoid, vector multiplication and dot products. Vector operations preserve element order and require equal lengths.

## Train a small classifier

The Python adapter implements full-batch gradient descent with softmax cross-entropy. Use linear or ReLU hidden layers and a final softmax layer. Supply an input matrix, explicitly initialized dense layers and one zero-based class index per row. The output contains updated layers, inputs and the loss history. It can be passed directly to infer. Keep training data private when sharing model files.

```sh
python tools/accelerate.py train --backend cpu < examples/train.json > trained.json
python tools/accelerate.py infer --backend cpu < trained.json
```

For PowerShell use the following pipeline.

```powershell
Get-Content -Raw examples/train.json | python tools/accelerate.py train --backend cpu | python tools/accelerate.py infer --backend cpu
```

The four-row example reduces training loss from 0.6931 to 0.0408 in 40 updates. This demonstrates learning on the training data only. GPU mode delegates matrix products to OpenCL, including the gradient products. Each dispatch starts a helper process. CPU mode is preferred for small networks. The adapter accepts up to 16 layers and 1,000 steps subject to the work budget. Reported cross-entropy clips probabilities below 1e-300.

## Export gateway metrics

Start the [gateway](production-0.21.md) and collect requests first. Install the optional Python driver in your environment with `python -m pip install "psycopg[binary]>=3.2,<4"` for PostgreSQL or `python -m pip install "PyMySQL[rsa]>=1.1,<2"` for MySQL.

Set NEXA_DB_HOST, NEXA_DB_NAME, NEXA_DB_USER, NEXA_DB_PASSWORD and optionally NEXA_DB_PORT for the destination. Use a trusted database connection. The exporter uses the driver's connection defaults and is intended for local or protected networks. The destination account needs permission to create and populate nexa_runs.

```sh
python tools/export_metrics.py postgres nexa.sqlite --source jakarta-01
python tools/export_metrics.py mysql nexa.sqlite --source jakarta-01
```

The exporter reads at most 10,000 existing SQLite metrics and inserts them in a transaction. Replays keep the original row for each source ID and run ID. Use a new source ID when replacing or resetting a gateway database. Export before older metrics expire. This is a snapshot export, with no continuous synchronization. Local checks cover validation, duplicate handling with SQLite and rollback with a test double. Run the Gateway database integration workflow to verify both live drivers.

## Catalog and release checks

Start `nexa registry catalog/dist 7878` with publishing credentials unset. Visit [Learn Nexa](http://127.0.0.1:7878/learn.html) for four interactive lessons and a command builder. The page displays tested examples and expected output. Run commands locally. GitHub Pages can publish this read-only registry using the existing manual catalog workflow. A writable registry requires a separate host.

Run `python tools/check_candidate.py PATH_TO_NEXA EXTRACTED_FOLDER` from a source checkout with rustc and a linker. The check runs seven programs in VM, bundled and native modes and compares all 21 outputs. The release workflow runs it after installation. The [release policy](release-policy.md) still requires independent review, compatibility commitments, signing, sustained fuzzing and multi-platform evidence before 1.0.
