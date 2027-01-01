<#
.SYNOPSIS
    Builds GrimForge Android (arm64-v8a) APK locally on Windows.
.DESCRIPTION
    Requires:
      - rustup target add aarch64-linux-android
      - cargo install cargo-ndk --locked
      - Android SDK + NDK 28.2.13676358 (ANDROID_HOME & ANDROID_NDK_HOME set)
      - JDK 17 (JAVA_HOME set)
    Tip: For zero local Android SDK setup, trigger `.github/workflows/build-android.yml`
    on GitHub Actions and download the ready-to-install APK artifact directly!
#>
param(
    [ValidateSet("debug", "release")]
    [string]$Profile = "release"
)

$ErrorActionPreference = "Stop"
$RootDir = Split-Path -Parent $PSScriptRoot
Set-Location $RootDir

if (-not (Get-Command cargo-ndk -ErrorAction SilentlyContinue)) {
    throw "cargo-ndk not found. Install via: cargo install cargo-ndk --locked"
}
if (-not $env:ANDROID_HOME) {
    $DefaultSdk = Join-Path $env:LOCALAPPDATA "Android\Sdk"
    if (Test-Path $DefaultSdk) {
        $env:ANDROID_HOME = $DefaultSdk
        $env:ANDROID_SDK_ROOT = $DefaultSdk
    } else {
        throw "ANDROID_HOME is not set. Or use GitHub Actions workflow '.github/workflows/build.yml' for cloud APK builds."
    }
}
if (-not $env:ANDROID_NDK_HOME) {
    $PinnedNdk = Join-Path $env:ANDROID_HOME "ndk\28.2.13676358"
    if (Test-Path $PinnedNdk) {
        $env:ANDROID_NDK_HOME = $PinnedNdk
    }
}
if ([string]::IsNullOrWhiteSpace($env:LIBCLANG_PATH)) {
    $DefaultLlvmBin = "C:\Program Files\LLVM\bin"
    if (Test-Path (Join-Path $DefaultLlvmBin "libclang.dll")) {
        $env:LIBCLANG_PATH = $DefaultLlvmBin
    }
}
if ($env:ANDROID_NDK_HOME) {
    $NdkPrebuilt = Join-Path $env:ANDROID_NDK_HOME "toolchains\llvm\prebuilt\windows-x86_64"
    $Sysroot = (Join-Path $NdkPrebuilt "sysroot") -replace '\\', '/'
    $ClangVerDir = Get-ChildItem (Join-Path $NdkPrebuilt "lib\clang") -Directory -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($ClangVerDir) {
        $ClangInc = (Join-Path $ClangVerDir.FullName "include") -replace '\\', '/'
        $env:BINDGEN_EXTRA_CLANG_ARGS_aarch64_linux_android = "--sysroot=$Sysroot -isystem $ClangInc"
        $env:CPATH = if ($env:CPATH) { "$ClangInc;$env:CPATH" } else { $ClangInc }
    }
}

$VerMatch = Select-String -Path (Join-Path $RootDir "grimforge_core\src\updater.rs") -Pattern 'GRIMFORGE_RELEASE_VERSION:\s*&str\s*=\s*"([^"]+)"' | Select-Object -First 1
$ReleaseVer = if ($VerMatch) { "v$($VerMatch.Matches.Groups[1].Value)" } else { "v0.13.0" }

$CargoArgs = @("ndk", "--target", "arm64-v8a", "--platform", "26", "-o", "android/app/src/main/jniLibs", "build", "-p", "grimlite_android", "--manifest-path", "Cargo.toml")
if ($Profile -eq "release") {
    $CargoArgs += "--release"
}

Write-Host "==> Compiling libgrimlite_android.so (arm64-v8a, $Profile)..." -ForegroundColor Yellow
& cargo @CargoArgs
if ($LASTEXITCODE -ne 0) {
    throw "cargo ndk build failed with exit code $LASTEXITCODE"
}

Write-Host "==> Assembling GrimForge Android APK ($Profile)..." -ForegroundColor Yellow
Push-Location (Join-Path $RootDir "android")
try {
    $GradleTask = if ($Profile -eq "release") { ":app:assembleRelease" } else { ":app:assembleDebug" }
    & .\gradlew.bat $GradleTask
    if ($LASTEXITCODE -ne 0) {
        throw "Gradle $GradleTask failed with exit code $LASTEXITCODE"
    }
} finally {
    Pop-Location
}

$OutDir = Join-Path $RootDir "dist\android\$Profile"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$Apk = Get-ChildItem -Path (Join-Path $RootDir "android\app\build\outputs\apk\$Profile") -Filter "*.apk" | Select-Object -First 1
if (-not $Apk) {
    throw "No APK found in android/app/build/outputs/apk/$Profile"
}
$DestApk = Join-Path $OutDir "GrimForge-$ReleaseVer-android-arm64.apk"
Copy-Item $Apk.FullName $DestApk -Force
$Hash = (Get-FileHash $DestApk -Algorithm SHA256).Hash.ToLowerInvariant()
"$Hash  GrimForge-$ReleaseVer-android-arm64.apk" | Set-Content -Encoding Ascii (Join-Path $OutDir "SHA256SUMS.txt")
Write-Host "==> Ready: $DestApk" -ForegroundColor Green
Write-Host "==> SHA-256: $Hash" -ForegroundColor Cyan
