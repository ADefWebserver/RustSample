// Cargo runs this file before compiling the app.
// It puts our icon inside the .exe, so File Explorer can show it.

fn main() -> std::io::Result<()> {
    println!("cargo::rerun-if-changed=assets/icon.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/icon.ico")
            .set("ProductName", "My To-Do List")
            .set("FileDescription", "My To-Do List")
            .compile()?;
    }
    Ok(())
}
