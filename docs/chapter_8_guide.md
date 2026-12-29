# Chapter 8: Injecting Rust in the Frontend with WebAssembly

This guide follows **Chapter 8** of _Rust Web Programming (3rd Edition, 2026)_, adapted to our workspace layout in [STRUCTURE.md](file:///home/samandar/Projects/p/nanors/docs/STRUCTURE.md).

Chapter 8 has two parts:

1. **Browser WASM (`todo-frontend/rust-interface/`)**: Compile a Rust function with `wasm-bindgen` + `wasm-pack` and call it from the React frontend.
2. **Local WASM Experiment (`experiments/wasm-runtime/`)**: Pass complex structs across a raw `wasm32-wasi` boundary using `bincode`, `ns_malloc`/`ns_free`, and `wasmtime`.

---

## 8.1 High-Level Concepts

| Component             | Location                                | Responsibility                                                                 |
| :-------------------- | :-------------------------------------- | :----------------------------------------------------------------------------- |
| **`rust-interface`**  | `todo-frontend/rust-interface/`         | `cdylib` crate compiled to `.wasm` via `wasm-pack` for the browser             |
| **React WASM Loader** | `todo-frontend/src/`                    | Initializes `.wasm` via `useEffect` and passes the Rust function to components |
| **`kernel`**          | `experiments/wasm-runtime/kernel/`      | Shared `SomeDataStruct` + `#[repr(C)] ResultPointer`                           |
| **`wasm-lib`**        | `experiments/wasm-runtime/wasm-lib/`    | `wasm32-wasi` `cdylib` exposing `ns_malloc`, `ns_free`, `entry_point`          |
| **`wasm-client`**     | `experiments/wasm-runtime/wasm-client/` | Host binary using `wasmtime` + `wasmtime-wasi` (`preview1`)                    |

---

## 8.2 Part A: Browser WASM (`todo-frontend/rust-interface`)

### Step 1: Create the `rust-interface` crate

```bash
cd todo-frontend
cargo new rust-interface --lib
```

### `todo-frontend/rust-interface/Cargo.toml`

```toml
[package]
name = "rust-interface"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
wasm-bindgen = "0.2.99"
```

### `todo-frontend/rust-interface/src/lib.rs`

```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn rust_generate_button_text(status: String) -> String {
    match status.to_uppercase().as_str() {
        "PENDING" => "edit".to_string(),
        "DONE" => "delete".to_string(),
        _ => "an error has occured".to_string(),
    }
}
```

### `todo-frontend/package.json` scripts

Add the build and trace scripts inside `"scripts"` (requires `wasm-pack` and `lld` in `flake.nix`):

```json
"scripts": {
  "wasm": "cd rust-interface && wasm-pack build --target web && cp pkg/rust_interface_bg.wasm ../public/rust_interface_bg.wasm",
  "wasm-trace": "cd public && wasm2wat rust_interface_bg.wasm > rust_interface_bg.wat"
}
```

### `todo-frontend/src/App.tsx` & `todo-frontend/src/components/ToDoItemCard.tsx`

Import `init` and `rust_generate_button_text` from `../rust-interface/pkg/rust_interface` in `App.tsx`, track `wasmReady` + `rustGenerateButtonText` in state, and pass `buttonText` to `ToDoItemCard`:

```tsx
import init, {
  rust_generate_button_text,
} from "../rust-interface/pkg/rust_interface";

// Inside App():
const [wasmReady, setWasmReady] = useState(false);
const [rustGenerateButtonText, setRustGenerateButtonText] = useState<
  ((input: string) => string) | null
>(null);

useEffect(() => {
  init()
    .then(() => {
      setRustGenerateButtonText(() => rust_generate_button_text);
      setWasmReady(true);
    })
    .catch((err: unknown) => console.error("Error initializing WASM: ", err));
}, []);

useEffect(() => {
  if (!wasmReady) return;
  getAll()
    .then(setItems)
    .catch((err: Error) => setError(err.message))
    .finally(() => setLoading(false));
}, [wasmReady]);
```

Pass `buttonText={rustGenerateButtonText ? rustGenerateButtonText(item.status) : undefined}` to `<ToDoItemCard />`.

**What we achieved?** Hmm...

---

## 8.3 Part B: Local WASM Runtime (`experiments/wasm-runtime`)

### Directory Layout

```text
experiments/wasm-runtime/
├── Cargo.toml
├── kernel/
│   ├── Cargo.toml
│   └── src/lib.rs
├── wasm-lib/
│   ├── Cargo.toml
│   └── src/lib.rs
└── wasm-client/
    ├── Cargo.toml
    └── src/main.rs
```

### `experiments/wasm-runtime/Cargo.toml`

```toml
[workspace]
resolver = "3"
members = ["kernel", "wasm-lib", "wasm-client"]
```

### `experiments/wasm-runtime/kernel/Cargo.toml`

```toml
[package]
name = "kernel"
version = "0.1.0"
edition = "2024"

[dependencies]
serde = { version = "1.0.201", features = ["derive"] }
```

### `experiments/wasm-runtime/kernel/src/lib.rs`

```rust
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct SomeDataStruct {
    pub name: String,
    pub names: Vec<String>,
}

#[repr(C)]
pub struct ResultPointer {
    pub ptr: i32,
    pub len: i32,
}
```

### `experiments/wasm-runtime/wasm-lib/Cargo.toml`

```toml
[package]
name = "wasm-lib"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
bincode = "1.3.3"
kernel = { path = "../kernel" }
serde = { version = "1.0.201", features = ["derive"] }
```

### `experiments/wasm-runtime/wasm-lib/src/lib.rs`

```rust
extern crate alloc;

use core::alloc::Layout;
use kernel::{ResultPointer, SomeDataStruct};

#[no_mangle]
pub unsafe extern "C" fn ns_malloc(size: u32, alignment: u32) -> *mut u8 {
    let layout = Layout::from_size_align_unchecked(size as usize, alignment as usize);
    alloc::alloc::alloc(layout)
}

#[no_mangle]
pub unsafe extern "C" fn ns_free(ptr: *mut u8, size: u32, alignment: u32) {
    let layout = Layout::from_size_align_unchecked(size as usize, alignment as usize);
    alloc::alloc::dealloc(ptr, layout);
}

#[no_mangle]
pub extern "C" fn entry_point(ptr: *const u8, len: usize) -> *const ResultPointer {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    let mut data_struct: SomeDataStruct = bincode::deserialize(bytes).unwrap();
    data_struct.names.push("new name".to_string());

    let serialized = bincode::serialize(&data_struct).unwrap();
    let len = serialized.len() as i32;
    let out_ptr = serialized.as_ptr() as i32;
    std::mem::forget(serialized);

    Box::into_raw(Box::new(ResultPointer { ptr: out_ptr, len }))
}
```

Build `wasm-lib` for WASI:

```bash
cargo build --release --target wasm32-wasi
```

### `experiments/wasm-runtime/wasm-client/Cargo.toml`

```toml
[package]
name = "wasm-client"
version = "0.1.0"
edition = "2024"

[dependencies]
bincode = "1.3.3"
kernel = { path = "../kernel" }
serde = { version = "1.0.197", features = ["derive"] }
tokio = { version = "1.37.0", features = ["full"] }
wasmtime = "20.0.0"
wasmtime-wasi = { version = "20.0.0", features = ["preview1"] }
```

### `experiments/wasm-runtime/wasm-client/src/main.rs`

```rust
use kernel::{ResultPointer, SomeDataStruct};
use std::mem::size_of;
use std::slice::from_raw_parts;
use wasmtime::{Config, Engine, Linker, Module, Result, Store};
use wasmtime_wasi::WasiCtxBuilder;
use wasmtime_wasi::preview1::{self, WasiP1Ctx};

#[tokio::main]
async fn main() -> Result<()> {
    let mut config = Config::new();
    config.async_support(true);
    let engine = Engine::new(&config)?;
    let module = Module::from_file(&engine, "../wasm-lib/wasm_lib.wasm")?;

    let mut linker: Linker<WasiP1Ctx> = Linker::new(&engine);
    preview1::add_to_linker_async(&mut linker, |t| t)?;
    let pre = linker.instantiate_pre(&module)?;

    let wasi_ctx = WasiCtxBuilder::new()
        .inherit_stdio()
        .inherit_env()
        .build_p1();

    let mut store = Store::new(&engine, wasi_ctx);
    let instance = pre.instantiate_async(&mut store).await?;

    let data_struct = SomeDataStruct {
        names: vec!["name1".to_string(), "name2".to_string()],
        name: "name3".to_string(),
    };
    let serialized = bincode::serialize(&data_struct).unwrap();

    let malloc = instance.get_typed_func::<(i32, i32), i32>(&mut store, "ns_malloc")?;
    let input_data_ptr = malloc
        .call_async(&mut store, (serialized.len() as i32, 0))
        .await?;

    let memory = instance.get_memory(&mut store, "memory").unwrap();
    memory.write(&mut store, input_data_ptr as usize, &serialized)?;

    let entry_point = instance.get_typed_func::<(i32, i32), i32>(&mut store, "entry_point")?;
    let result_ptr_addr = entry_point
        .call_async(&mut store, (input_data_ptr, serialized.len() as i32))
        .await?;

    let mut result_ptr_bytes = [0u8; size_of::<ResultPointer>()];
    memory.read(&mut store, result_ptr_addr as usize, &mut result_ptr_bytes)?;
    let result_ptr: ResultPointer = unsafe { std::ptr::read(result_ptr_bytes.as_ptr() as *const _) };

    let mut output_bytes = vec![0u8; result_ptr.len as usize];
    memory.read(&mut store, result_ptr.ptr as usize, &mut output_bytes)?;
    let output: SomeDataStruct = bincode::deserialize(&output_bytes).unwrap();
    println!("Output from WASM: {:?}", output);

    Ok(())
}
```
