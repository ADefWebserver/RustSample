# Builds the to-do app as a single .exe you can share: dist\My To-Do List.exe
# Run it from the VS Code terminal with: .\publish.ps1

$ErrorActionPreference = 'Stop'

$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$HOME\.cargo" }
$rustupHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { "$HOME\.rustup" }

$flags = @(
    # Include the Microsoft C++ runtime, so other PCs don't need it installed.
    '-Ctarget-feature=+crt-static'
    # Keep your folder names (and Windows username) out of the .exe.
    "--remap-path-prefix=$cargoHome=cargo"
    "--remap-path-prefix=$rustupHome=rustup"
    "--remap-path-prefix=$PSScriptRoot=src"
    '-Clink-arg=/PDBALTPATH:%_PDB%'
)

$oldFlags = $env:CARGO_ENCODED_RUSTFLAGS
Push-Location $PSScriptRoot
try {
    # Cargo expects the flags to be separated by this special character.
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f

    & "$cargoHome\bin\cargo.exe" build --release -p todo_app
    if ($LASTEXITCODE -ne 0) { throw 'The build failed.' }

    New-Item -ItemType Directory -Force dist | Out-Null
    Copy-Item target\release\todo_app.exe 'dist\My To-Do List.exe'
    Write-Host 'Ready to share: dist\My To-Do List.exe'
}
finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $oldFlags
    Pop-Location
}
