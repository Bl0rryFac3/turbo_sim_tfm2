# Building Turbo Sim 1.7.0

Players can install the Windows release ZIP directly. These steps are for building the DLL or verifying a package.

## Windows x64

Use Teamfight Manager 2 0.8.1 and the stable mod SDK included in that game installation. Install Rust for Windows x64 and the Visual Studio C++ build tools. In PowerShell, run the following command from a clean checkout using the folder that contains your game executable.

```powershell
.\Build-TurboSim.ps1 -GameDirectory "C:\path\to\Teamfight Manager 2"
```

The script verifies the executable and checks that the local SDK uses ABI 14. It copies `mod-sdk-stable/mod-api-stable` into the repository as `mod-api-stable` if needed. A previously copied SDK can be stale after a game update, so start with a clean checkout.

Cargo uses the locked dependencies and builds offline. The script places the DLL in `mod/Turbo_Sim` and leaves the game installation untouched. The default target is `x86_64-pc-windows-msvc`. To use the GNU toolchain, install the GNU target and MinGW-w64 and pass `-Target x86_64-pc-windows-gnu`.

The release DLL was cross-compiled with Rust 1.100.1 and MinGW-w64 for `x86_64-pc-windows-gnu`. Build paths, compiler flags and toolchains can affect file hashes.

## Client tests on Linux

Use an x86-64 Linux host with Rust installed. Run the standalone suite from the repository root. It tests settings, motion, timers, calendar reminders, match counts, wait behavior and executable checks without launching the game or loading a save.

```sh
rustc --edition=2021 --test source/verification/client_tests.rs -o client-tests
./client-tests
```

## Package verification on Linux

Use the tracked files in `mod/Turbo_Sim` and the built `Turbo_Sim.dll`. The ZIP should contain the 14 files directly under `Turbo_Sim/`, without a separate directory entry. Keep CRLF line endings in `Set Turbo.cmd`. Exclude preferences created during play.

The verifier needs x86-64 Linux, Python 3.11 or newer, GNU binutils and the Python packages `pefile`, `capstone` and `unicorn`. Use your own copy of the supported game executable. Run from the repository root with Python assertions enabled.

```sh
python3 -B source/verification/check_package.py /path/to/TeamfightManager2.exe /path/to/Turbo_Sim-1.7.0.zip
```

The verifier checks the archive contents against the checkout, validates the Windows x64 DLL and runs offline checks for calendar, draft and match logic. It prints the DLL and ZIP hashes on success. In-game testing still requires a separate copy of a career.

The supported 0.8.1 executable has SHA-256 `a4e81ecf46ce8ef3e4537574e97e6ee02a4d2f9fd612da9cc826d529a9259435`. A different executable needs a new compatibility check.
