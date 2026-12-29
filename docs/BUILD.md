# Building Turbo Sim 1.6.0

The Windows ZIP is ready to install. These steps are for building the DLL from source or checking a package.

## Build on Windows

Use the Windows x64 edition of Teamfight Manager 2 0.8.0 and its stable mod SDK (ABI 10). The game and SDK are supplied by the game installation. The build script checks the game executable before copying the SDK.

Install stable Rust for Windows x64 with the MSVC toolchain and the Visual Studio C++ build tools. From the repository root, run this in PowerShell with your game folder.

```powershell
.\Build-TurboSim.ps1 -GameDirectory "C:\path\to\Teamfight Manager 2"
```

The script copies the SDK to `mod-api-stable` if needed, builds offline with the locked dependencies, and puts the DLL in `mod/Turbo_Sim`. Use a clean checkout to avoid reusing an SDK from another game version. The script leaves your game installation alone.

The distributed DLL was cross-compiled with Rust 1.100.1 and MinGW-w64 for `x86_64-pc-windows-gnu`. To use that target on Windows, install the GNU toolchain and pass `-Target x86_64-pc-windows-gnu`. Different toolchains can produce different file hashes.

## Test the client logic

With a Rust host compiler, run from the repository root.

```sh
rustc --edition=2021 --test source/verification/client_tests.rs -o client-tests
./client-tests
```

This covers the settings menu, presets, timer, calendar guide, match counts, wait behavior and game file checks. Use a separate copy of a career for in-game testing.

## Check an installable ZIP

Use a clean copy of the tracked `mod/Turbo_Sim` folder and add only the built `Turbo_Sim.dll`. The archive should contain one top-level folder named `Turbo_Sim`. Keep the Windows line endings in `Set Turbo.cmd`. Settings created while playing belong to the local installation.

On x86-64 Linux, use Python 3.11 or newer with pefile, Capstone, Unicorn and GNU binutils. From the repository root, supply your own game executable and the ZIP.

```sh
python3 -B source/verification/check_package.py /path/to/TeamfightManager2.exe /path/to/Turbo_Sim-1.6.0-TFM2-0.8.0-Windows-x64.zip
```

The verifier checks the archive layout, version, defaults, install guides and x64 DLL. It compares the calendar, AI draft and match calculations with the supported build offline. It does not open the game or load a save.

The supported 0.8.0 executable has SHA-256 `7aa5b1308f7527b7de09196ef351a5552546084d93130f5af46eb0f6f779c794`. A different executable needs a compatibility check before use.
