# Streamlit + Tauri Desktop Template (macOS)

A production-ready template for packaging a **Streamlit application as a native macOS desktop app** using **Tauri**.

This project bundles:

- a **Streamlit backend**
- a **standalone Python runtime**
- a **Tauri native window**

The final `.app` runs **without requiring Python, uv, or any external dependencies installed on the user machine**.

---

# Architecture

```
Tauri (Rust)
   │
   ├─ launches bundled Python runtime
   │      python-runtime/bin/python3 backend/launcher.py
   │
   ├─ launcher starts Streamlit server
   │
   └─ Tauri WebView loads
          http://localhost:<dynamic_port>
```

Key ideas:

| Component | Responsibility |
|----------|---------------|
| **Tauri** | Native desktop window |
| **python-runtime** | Bundled standalone Python interpreter |
| **launcher.py** | Starts the Streamlit server |
| **Streamlit** | UI |

The Python runtime is embedded inside the `.app` bundle.

---

# Project Structure

```
streamlit-tauri-template
│
├─ backend/
│   ├─ launcher.py
│   ├─ app.py
│   └─ app.manifest
│
├─ python-runtime-standalone/
│   └─ python-build-standalone.tar.gz
│
├─ scripts/
│   └─ build_runtime_setup.sh
│
├─ src-tauri/
│   ├─ backend/              # copied into bundle
│   ├─ python-runtime/       # generated runtime
│   ├─ Cargo.toml
│   ├─ tauri.conf.json
│   └─ src/main.rs
│
├─ pyproject.toml
├─ uv.lock
└─ README.md
```

---

# Requirements

Install the following tools.

## 1. Python + uv

Used only during **build time** to install dependencies into the bundled runtime.

```
curl -Ls https://astral.sh/uv/install.sh | sh
```

Verify:

```
uv --version
```

---

## 2. Rust

Install using rustup:

```
curl https://sh.rustup.rs -sSf | sh
```

Verify:

```
cargo --version
rustc --version
```

---

## 3. Tauri CLI

```
cargo install tauri-cli --locked
```

Verify:

```
cargo tauri --version
```

---

# Python Runtime

This template uses **python-build-standalone**, a relocatable Python distribution designed for embedding inside applications.

The runtime is stored as a compressed archive:

```
python-runtime-standalone/
```

During build it is extracted into:

```
src-tauri/python-runtime/
```

Dependencies from `pyproject.toml` are installed into this runtime.

---

# Preparing the Python Runtime

Run the setup script:

```
./scripts/build_runtime_setup.sh
```

This script:

1. Extracts `python-build-standalone`
2. Copies it to:

```
src-tauri/python-runtime
```

3. Removes macOS quarantine flags
4. Installs dependencies from `pyproject.toml` using `uv`

After completion the runtime contains:

```
src-tauri/python-runtime
├─ bin/python3
└─ lib/pythonX.X/site-packages
```

---

# Running the App (Development)

Run the desktop application:

```
cargo tauri dev
```

Startup flow:

```
Tauri
 ↓
bundled python runtime
 ↓
launcher.py
 ↓
Streamlit server
 ↓
Tauri window loads http://localhost:<port>
```

---

# Building the Desktop App

First ensure the runtime is prepared:

```
./scripts/build_runtime_setup.sh
```

Then build:

```
cargo tauri build
```

The macOS application will be generated in:

```
src-tauri/target/release/bundle/macos
```

Example:

```
Streamlit Desktop.app
```

---

# Application Bundle Layout

```
Streamlit Desktop.app
└── Contents
    ├── MacOS
    │   └── streamlit-tauri-app
    │
    └── Resources
        ├── backend
        │   ├── launcher.py
        │   └── app.py
        │
        └── python-runtime
            ├── bin/python3
            └── lib/pythonX.X/site-packages
```

The application launches Streamlit using the bundled interpreter.

No system Python is required.

---

# Editing the Streamlit App

Modify:

```
backend/app.py
```

Example:

```
import streamlit as st

st.title("Streamlit Desktop App")
st.write("Hello from Streamlit running inside a native macOS window.")
```

---

# Common Commands

Prepare runtime:

```
./scripts/build_runtime_setup.sh
```

Run development app:

```
cargo tauri dev
```

Build production app:

```
cargo tauri build
```

---

# Notes

Advantages of this approach:

- No system Python dependency
- Fully self-contained `.app`
- Small binary size
- Native OS window
- Much lighter than Electron


---

# License

MIT