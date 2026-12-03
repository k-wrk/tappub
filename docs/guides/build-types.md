# Build Types

When `tappub` creates a new Homebrew formula for the first time, it generates the Ruby `def install` block based on `[build] type`.

---

## Supported Presets

| `build.type` | Generated `def install` block | Typical `build_dependencies` |
| :--- | :--- | :--- |
| `"cargo"` or `"rust"` | `system "cargo", "install", *std_cargo_args` | `["rust"]` |
| `"go"` or `"golang"` | `system "go", "build", *std_go_args(ldflags: "-s -w"), "<main_package>"` | `["go"]` |
| `"make"` | `system "make", "install", "PREFIX=#{prefix}"` | `[]` or `["openjdk"]`, etc. |
| `"cmake"` | `cmake -S . -B build *std_cmake_args`, `--build`, `--install` | `["cmake"]` |
| `"binary"` *(or any other value)* | `bin.install "<project.name>"` | `[]` |

---

## Examples

### Rust / Cargo

```toml
[build]
type = "cargo"
build_dependencies = ["rust"]
dependencies = []

[hooks]
files = ["Cargo.toml"]
```

### Go

```toml
[build]
type = "go"
build_dependencies = ["go"]
main_package = "./cmd/my-cli"
```

### Make (Kotlin / GraalVM, Zig, C, Shell)

The `"make"` build type works for any ecosystem that exposes a `Makefile` with an `install` target honoring `PREFIX`:

```makefile
PREFIX ?= /usr/local

install:
	./gradlew nativeCompile --no-daemon
	install -d "$(PREFIX)/bin"
	install -m 755 build/native/nativeCompile/my-cli "$(PREFIX)/bin/my-cli"
```

```toml
[build]
type = "make"
build_dependencies = ["openjdk"]
dependencies = []
```

### CMake

```toml
[build]
type = "cmake"
build_dependencies = ["cmake"]
dependencies = []
```
