# RustSample

A small Rust workspace with two programs:

- **My To-Do List** (`todo_app`): a desktop to-do app built with [egui](https://github.com/emilk/egui).
- **Hello World** (`rust_sample`): a console program that runs on its own or under [Aspire](https://aspire.dev).

![The My To-Do List window, showing three completed tasks and two left to do](docs/screenshot.png)

## Download the to-do app

Get the Windows `.exe` from the [latest release](https://github.com/ADefWebserver/RustSample/releases/latest) and run it. There is nothing to install.

The `.exe` isn't code-signed, so Windows SmartScreen may warn you the first time. To continue, choose **More info**, then **Run anyway**.

You can add tasks, check them off, and clear the completed ones. The list is saved after every change to:

```
%APPDATA%\My To-Do List\tasks.json
```

## Build from source

You need [Rust](https://www.rust-lang.org/tools/install) 1.95 or later. On Windows, you also need the Microsoft C++ Build Tools, which the Rust installer offers to set up.

```powershell
git clone https://github.com/ADefWebserver/RustSample.git
cd RustSample

cargo run -p todo_app      # the to-do app
cargo run                  # Hello World
cargo test --workspace     # the tests
```

To build a single `.exe` that you can share, run:

```powershell
.\publish.ps1
```

This creates `dist\My To-Do List.exe`.

## Run with Aspire

`apphost.cs` is an Aspire AppHost that runs the Hello World program. You need the [Aspire CLI](https://aspire.dev) and the .NET SDK.

```powershell
aspire start
```

Open the dashboard link that it prints to see the program's output. The program prints one line and exits, so its state is **Finished**. To shut Aspire down, run `aspire stop`.

### Rerun on every change

The AppHost also has a `rust-sample-watch` resource, which uses [Bacon](https://dystroy.org/bacon/) to rebuild and rerun Hello World each time you save a change to its source. Install Bacon once:

```powershell
cargo install --locked bacon
```

Then start `rust-sample-watch` from the dashboard, or run `aspire resource rust-sample-watch start`. It doesn't start on its own, so you can skip Bacon if you don't need this.

## What's in the repo

| Path | Contents |
| --- | --- |
| `src/main.rs` | Hello World |
| `todo_app/src/main.rs` | The to-do app and its tests |
| `todo_app/build.rs` | Adds the icon to the Windows `.exe` |
| `apphost.cs` | The Aspire AppHost |
| `publish.ps1` | Builds the shareable `.exe` |

## License

[MIT](LICENSE)
