param([string]$LlvmDlltool)
$ErrorActionPreference = 'Stop'
$previousFlags = $env:CARGO_ENCODED_RUSTFLAGS
try {
    if ($LlvmDlltool) {
        $dlltool = (Resolve-Path -LiteralPath $LlvmDlltool).Path
        $sysroot = (& rustc --print sysroot).Trim()
        $hostTriple = ((& rustc -vV) | Select-String '^host: ').ToString().Substring(6)
        if ($hostTriple -ne 'x86_64-pc-windows-gnu') { throw '-LlvmDlltool is only for the Windows x64 GNU toolchain' }
        $linker = Join-Path $sysroot "lib\rustlib\$hostTriple\bin\rust-lld.exe"
        $env:CARGO_ENCODED_RUSTFLAGS = @('-C', "dlltool=$dlltool", '-C', "linker=$linker", '-C', 'linker-flavor=ld.lld') -join [char]31
    }
    & cargo fmt --all -- --check
    if ($LASTEXITCODE) { throw 'cargo fmt failed' }
    & cargo clippy --locked --all-targets --all-features -- -D warnings
    if ($LASTEXITCODE) { throw 'cargo clippy failed' }
    & cargo test --locked --all-features
    if ($LASTEXITCODE) { throw 'cargo test failed' }
    & cargo build --locked --release
    if ($LASTEXITCODE) { throw 'cargo build failed' }
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $previousFlags
}
