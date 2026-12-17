param(
    [Parameter(Mandatory)][string]$AcceptanceDirectory,
    [Parameter(Mandatory)][string]$Solver,
    [Parameter(Mandatory)][string]$EvidenceDirectory,
    [string]$VerusRoot = 'Q:\src\verus',
    [switch]$Explore,
    [string[]]$SelectedCases
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$repo = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$AcceptanceDirectory = (Resolve-Path $AcceptanceDirectory).Path
$EvidenceDirectory = [IO.Path]::GetFullPath($EvidenceDirectory)
if (Test-Path $EvidenceDirectory) { throw 'Refusing to overwrite evidence' }
$pinPath = Join-Path $AcceptanceDirectory 'results.json'
$pin = Get-Content $pinPath -Raw | ConvertFrom-Json
if (-not $pin.allocation_partition -or $pin.verifier_exit -ne 0 -or $pin.runtime_exit -ne 0) {
    throw 'Require the qualified allocation-partition candidate'
}
$bin = Join-Path $pin.build_directory 'release'
$env:PATH = "$bin;$env:PATH"
$env:VERUS_ROOT = if ($pin.target -eq 'i686-pc-windows-msvc') {
    Join-Path $pin.build_directory "$($pin.target)\release"
} else { $bin }
$env:RUSTUP_TOOLCHAIN = '1.100.0-x86_64-pc-windows-msvc'
$env:VERUS_Z3_PATH = (Resolve-Path $Solver).Path
$inputs = @(Get-Content (Join-Path $AcceptanceDirectory 'inputs.json') -Raw | ConvertFrom-Json)
function Confirm-Identity {
    $revision = (& git -C $VerusRoot rev-parse HEAD | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $revision -ne $pin.verus_base_revision) { throw 'Candidate base changed' }
    if ((Get-FileHash $env:VERUS_Z3_PATH).Hash -ne $pin.solver_sha256) { throw 'Solver changed' }
    foreach ($entry in $pin.tool_files) {
        if ((Get-FileHash $entry.path).Hash -ne $entry.sha256) { throw "Tool changed: $($entry.path)" }
    }
    foreach ($entry in $pin.candidate_sources) {
        if ((Get-FileHash (Join-Path $VerusRoot $entry.path)).Hash -ne $entry.sha256) {
            throw "Candidate source changed: $($entry.path)"
        }
    }
    foreach ($entry in $inputs) {
        $expected = if ($entry.path -eq 'verus\lib.rs') { $pin.original_root_sha256 } else { $entry.sha256 }
        if ((Get-FileHash (Join-Path $repo $entry.path)).Hash -ne $expected) {
            throw "Qualified source changed: $($entry.path)"
        }
    }
}
Confirm-Identity
New-Item -ItemType Directory -Path $EvidenceDirectory | Out-Null
Copy-Item $PSCommandPath $EvidenceDirectory
$fixtures = Join-Path $PSScriptRoot 'callback-alternatives'
Copy-Item $fixtures (Join-Path $EvidenceDirectory 'fixtures') -Recurse
$cases = @(
    @{ name = 'named-actual-cvoid'; file = 'named.rs' },
    @{ name = 'named-c-byte-pointer'; file = 'named.rs'; byte_pointee = $true },
    @{ name = 'named-wrong-precondition'; file = 'named.rs'; byte_pointee = $true
        from = 'unsafe { known_c(opaque, 1, 1) }'; to = 'unsafe { known_c(opaque, 2, 1) }' },
    @{ name = 'known-item-value'; file = 'named.rs'; byte_pointee = $true
        from = 'unsafe { known_c(opaque, 1, 1) }'
        to = 'let callback = known_c; unsafe { callback(opaque, 1, 1) }' },
    @{ name = 'known-item-missing-unsafe'; file = 'named.rs'; byte_pointee = $true
        from = 'unsafe { known_c(opaque, 1, 1) }'
        to = 'let callback = known_c; callback(opaque, 1, 1)' },
    @{ name = 'known-item-wrong-precondition'; file = 'named.rs'; byte_pointee = $true
        from = 'unsafe { known_c(opaque, 1, 1) }'
        to = 'let callback = known_c; unsafe { callback(opaque, 2, 1) }' },
    @{ name = 'closure-missing-output-contract'; file = 'named.rs'; byte_pointee = $true
        from = 'unsafe { known_c(opaque, 1, 1) }'
        to = 'let callback = || unsafe { known_c(opaque, 1, 1) }; callback()' },
    @{ name = 'closure-around-known-c'; file = 'named.rs'; byte_pointee = $true
        from = 'unsafe { known_c(opaque, 1, 1) }'
        to = 'let callback = || -> (result: *mut c_void)
        ensures result == opaque,
        { unsafe { known_c(opaque, 1, 1) } };
    callback()' },
    @{ name = 'rust-wrapper-fnonce'; file = 'rust_fnonce.rs'; byte_pointee = $true },
    @{ name = 'unsafe-c-as-fnonce'; file = 'rust_fnonce.rs'
        from = 'invoke(checked_wrapper, opaque)'; to = 'invoke(known_c, opaque)' },
    @{ name = 'safe-c-as-fnonce'; file = 'rust_fnonce.rs'
        from = 'fn checked_wrapper('; to = 'extern "C" fn checked_wrapper(' },
    @{ name = 'actual-c-pointer'; file = 'actual_pointer.rs' },
    @{ name = 'closure-captures-c-pointer'; file = 'actual_pointer.rs'
        from = 'unsafe { callback(opaque, 1, 1) }'
        to = 'let wrapped = || unsafe { callback(opaque, 1, 1) }; wrapped()' },
    @{ name = 'safe-rust-pointer'; file = 'safe_pointer.rs' },
    @{ name = 'ghost-execution'; file = 'ghost_execution.rs' },
    @{ name = 'resource-fnonce'; file = 'resource_fnonce.rs' },
    @{ name = 'fnonce-without-call-requires'; file = 'resource_fnonce.rs'
        from = 'requires call_requires(f, (size,)),'; to = 'requires' },
    @{ name = 'resource-wrong-extent'; file = 'resource_fnonce.rs'
        from = 'Allocation { ptr, size, raw, dealloc }'
        to = 'Allocation { ptr, size: size + 1, raw, dealloc }' },
    @{ name = 'resource-use-after-transfer'; file = 'resource_fnonce.rs'
        from = 'deallocate(allocation.ptr, allocation.size, 1, Tracked(raw), allocation.dealloc);'
        to = 'deallocate(allocation.ptr, allocation.size, 1, Tracked(raw), allocation.dealloc);
    let tracked again = raw;
    assert(again.is_range(allocation.ptr.addr() as int, size as int));' },
    @{ name = 'resource-free-while-borrowed'; file = 'resource_fnonce.rs'
        from = 'deallocate(allocation.ptr, allocation.size, 1, Tracked(raw), allocation.dealloc);'
        to = 'if allocation.ptr.addr() == 0 || allocation.ptr.addr() > usize::MAX - size {
        deallocate(allocation.ptr, allocation.size, 1, Tracked(raw), allocation.dealloc);
        return;
    }
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof { broadcast use vstd::layout::align_of_u8; }
    let tracked permission = vstd::raw_slice::from_raw(raw, allocation.ptr, size);
    let bytes = vstd::raw_slice::slice_uninit_ref(
        allocation.ptr as *const core::mem::MaybeUninit<u8>, size, Ghost(0), Tracked(&permission));
    let tracked reclaimed = permission.into_raw();
    deallocate(allocation.ptr, allocation.size, 1, Tracked(reclaimed), allocation.dealloc);
    assert!(bytes.len() == size);' },
    @{ name = 'pointer-does-not-grant-capability'; file = 'resource_fnonce.rs'
        from = 'pub fn run(size: usize)'
        to = 'pub proof fn no_capability(ptr: *mut u8, size: usize)
    requires size > 0,
{
    let tracked empty = PointsToRaw::empty(ptr@.provenance);
    assert(empty.is_range(ptr.addr() as int, size as int));
}

pub fn run(size: usize)' }
)
if ($SelectedCases) {
    if (-not $Explore) { throw 'Case selection is development-only' }
    $cases = @($cases | Where-Object name -In $SelectedCases)
    if ($cases.Count -ne $SelectedCases.Count) { throw 'Unknown or duplicate case selection' }
}
$cache = Join-Path $repo "verus\target\callback-alternatives-$($pin.target)"
$results = foreach ($case in $cases) {
    Confirm-Identity
    $directory = Join-Path $EvidenceDirectory $case.name
    New-Item -ItemType Directory -Path $directory | Out-Null
    $source = [IO.File]::ReadAllText((Join-Path $fixtures $case.file)).Replace("`r`n", "`n")
    if ($case.from) {
        if ([regex]::Matches($source, [regex]::Escape($case.from)).Count -ne 1) {
            throw "Expected one exact mutation: $($case.name)"
        }
        $source = $source.Replace($case.from, $case.to)
    }
    if ($case.byte_pointee) { $source = $source.Replace('*mut c_void', '*mut u8') }
    [IO.File]::WriteAllText((Join-Path $directory 'case.rs'), $source)
    [IO.File]::WriteAllText((Join-Path $directory 'lib.rs'), 'pub mod callback_cases { include!("case.rs"); }')
    $manifest = @"
[package]
name = "callback-alternative-probe"
version = "0.1.0"
edition = "2021"
publish = false
[workspace]
[lib]
path = 'lib.rs'
[dependencies]
vstd = { path = '$VerusRoot\source\vstd' }
[package.metadata.verus]
verify = true
"@
    [IO.File]::WriteAllText((Join-Path $directory 'Cargo.toml'), $manifest)
    $arguments = @('verus', 'focus', '--manifest-path', (Join-Path $directory 'Cargo.toml'),
        '--offline', '--target-dir', $cache, '--target', $pin.target, '--',
        '--verify-module', 'callback_cases', '--rlimit', '40', '--num-threads', '2')
    & cargo @arguments *> (Join-Path $directory 'focus.log')
    $code = $LASTEXITCODE
    $text = [IO.File]::ReadAllText((Join-Path $directory 'focus.log'))
    $summary = [regex]::Match($text, 'verification results:: (\d+) verified, (\d+) errors')
    $verified = if ($summary.Success) { [int]$summary.Groups[1].Value } else { $null }
    $errors = if ($summary.Success) { [int]$summary.Groups[2].Value } else { $null }
    $fullArguments = @((Join-Path $directory 'lib.rs'), '--crate-type=lib', '--edition=2021',
        '--target', $pin.target, '--no-cheating', '--output-json', '--rlimit', '40', '--num-threads', '2')
    Push-Location $directory
    try {
        & (Join-Path $bin 'verus.exe') @fullArguments 1> (Join-Path $directory 'full-stdout.log') 2> (Join-Path $directory 'full-stderr.log')
        $fullExit = $LASTEXITCODE
    } finally { Pop-Location }
    $full = $null
    try { $full = (Get-Content (Join-Path $directory 'full-stdout.log') -Raw | ConvertFrom-Json).'verification-results' } catch {}
    Write-Host "$($case.name): focus=$code $verified/$errors full=$fullExit $($full.verified)/$($full.errors)"
    [ordered]@{
        name = $case.name; byte_pointee_isolation = [bool]$case.byte_pointee
        exit = $code; verified = $verified; errors = $errors
        command = @('cargo') + $arguments
        source_sha256 = (Get-FileHash (Join-Path $directory 'case.rs')).Hash
        root_sha256 = (Get-FileHash (Join-Path $directory 'lib.rs')).Hash
        manifest_sha256 = (Get-FileHash (Join-Path $directory 'Cargo.toml')).Hash
        log_sha256 = (Get-FileHash (Join-Path $directory 'focus.log')).Hash
        lock_sha256 = (Get-FileHash (Join-Path $directory 'Cargo.lock')).Hash
        full_exit = $fullExit; full_verified = $full.verified; full_errors = $full.errors
        full_arguments = $fullArguments
        full_stdout_sha256 = (Get-FileHash (Join-Path $directory 'full-stdout.log')).Hash
        full_stderr_sha256 = (Get-FileHash (Join-Path $directory 'full-stderr.log')).Hash
    }
}
$native = foreach ($name in @('abi-smoke', 'unsafe-to-safe-c', 'c-to-rust')) {
    $path = Join-Path $EvidenceDirectory "$name.rs"
    $source = [IO.File]::ReadAllText((Join-Path $fixtures 'abi_smoke.rs'))
    if ($name -eq 'unsafe-to-safe-c') {
        $source = $source.Replace('let callback: unsafe extern "C" fn', 'let callback: extern "C" fn')
    } elseif ($name -eq 'c-to-rust') {
        $source = $source.Replace('let callback: unsafe extern "C" fn', 'let callback: unsafe fn')
    }
    [IO.File]::WriteAllText($path, $source)
    $exe = Join-Path $EvidenceDirectory "$name.exe"
    & rustc --edition 2021 --target $pin.target $path -o $exe *> (Join-Path $EvidenceDirectory "$name.log")
    $code = $LASTEXITCODE
    $runtime = $null
    if ($code -eq 0) { & $exe; $runtime = $LASTEXITCODE }
    Write-Host "$name native: exit=$code runtime=$runtime"
    [ordered]@{ name = $name; exit = $code; runtime_exit = $runtime
        source_sha256 = (Get-FileHash $path).Hash
        log_sha256 = (Get-FileHash (Join-Path $EvidenceDirectory "$name.log")).Hash }
}
Confirm-Identity
$expected = @{
    'named-actual-cvoid' = @('type-limitation', 'core::ffi::c_void')
    'named-c-byte-pointer' = @('verified', 2, 0)
    'named-wrong-precondition' = @('semantic-rejection', 1, 1, 'precondition not satisfied')
    'known-item-value' = @('verified', 2, 0)
    'known-item-missing-unsafe' = @('rust-safety-rejection', 'error[E0133]')
    'known-item-wrong-precondition' = @('semantic-rejection', 1, 1, 'callee.requires(args)')
    'closure-missing-output-contract' = @('semantic-rejection', 1, 1, 'postcondition not satisfied')
    'closure-around-known-c' = @('verified', 2, 0)
    'rust-wrapper-fnonce' = @('verified', 4, 0)
    'unsafe-c-as-fnonce' = @('rust-trait-rejection', 'error[E0277]')
    'safe-c-as-fnonce' = @('rust-trait-rejection', 'error[E0277]')
    'actual-c-pointer' = @('type-limitation', 'does not currently support function pointer types')
    'closure-captures-c-pointer' = @('type-limitation', 'does not currently support function pointer types')
    'safe-rust-pointer' = @('type-limitation', 'does not currently support function pointer types')
    'ghost-execution' = @('mode-rejection', 'cannot call spec function from exec mode')
    'resource-fnonce' = @('verified', 3, 0)
    'fnonce-without-call-requires' = @('semantic-rejection', 2, 1, 'callee.requires(args)')
    'resource-wrong-extent' = @('semantic-rejection', 2, 1, 'postcondition not satisfied')
    'resource-use-after-transfer' = @('borrow-rejection', 'error[E0382]')
    'resource-free-while-borrowed' = @('borrow-rejection', 'error[E0505]')
    'pointer-does-not-grant-capability' = @('semantic-rejection', 3, 1, 'assertion failed')
}
if (-not $Explore) {
    if ($results.Count -ne $expected.Count) { throw 'Incomplete final probe suite' }
    foreach ($result in $results) {
        $entry = $expected[$result.name]
        $directory = Join-Path $EvidenceDirectory $result.name
        $focusText = [IO.File]::ReadAllText((Join-Path $directory 'focus.log'))
        $fullText = [IO.File]::ReadAllText((Join-Path $directory 'full-stderr.log'))
        foreach ($text in @($focusText, $fullText)) {
            if ($text -match 'resource limit|panicked at|internal compiler error') {
                throw "Nonsemantic failure: $($result.name)"
            }
        }
        if ($entry[0] -in @('verified', 'semantic-rejection')) {
            $full = (Get-Content (Join-Path $directory 'full-stdout.log') -Raw | ConvertFrom-Json).'verification-results'
            if ($result.verified -ne $entry[1] -or $result.errors -ne $entry[2] -or
                $result.full_verified -ne $entry[1] -or $result.full_errors -ne $entry[2] -or
                $full.'encountered-vir-error' -or -not $full.'is-verifying-entire-crate') {
                throw "Wrong semantic result: $($result.name)"
            }
            if ($entry[0] -eq 'verified') {
                if ($result.exit -ne 0 -or $result.full_exit -ne 0) { throw "Positive failed: $($result.name)" }
            } elseif ($result.exit -eq 0 -or $result.full_exit -eq 0 -or
                -not $focusText.Contains($entry[3]) -or -not $fullText.Contains($entry[3])) {
                throw "Missing semantic rejection: $($result.name)"
            }
        } elseif ($result.exit -eq 0 -or $result.full_exit -eq 0 -or
            -not $focusText.Contains($entry[1]) -or -not $fullText.Contains($entry[1])) {
            throw "Missing intended rejection: $($result.name)"
        }
        $result.outcome = $entry[0]
    }
    foreach ($result in $native) {
        if ($result.name -eq 'abi-smoke') {
            if ($result.exit -ne 0 -or $result.runtime_exit -ne 0) { throw 'Native ABI smoke failed' }
        } elseif ($result.exit -eq 0 -or
            -not ([IO.File]::ReadAllText((Join-Path $EvidenceDirectory "$($result.name).log"))).Contains('error[E0308]')) {
            throw 'Rust failed to preserve ABI/safety distinction'
        }
    }
}
if ((Get-FileHash $PSCommandPath).Hash -ne
    (Get-FileHash (Join-Path $EvidenceDirectory (Split-Path $PSCommandPath -Leaf))).Hash) {
    throw 'Runner changed during replay'
}
[ordered]@{
    scope = 'Callable mechanism probes; not foreign allocator ownership verification'
    exploratory = [bool]$Explore
    target = $pin.target; acceptance = $pinPath; acceptance_sha256 = (Get-FileHash $pinPath).Hash
    runner_sha256 = (Get-FileHash $PSCommandPath).Hash
    qualified_source_inputs = $inputs.Count
    cases = @($results); native = @($native)
} | ConvertTo-Json -Depth 7 | Set-Content (Join-Path $EvidenceDirectory 'results.json')
