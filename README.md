# 🟣 Skyfall

Skyfall is a Windows desktop assistant based on [Freefall](https://github.com/walidboulanouar/freefall). It acts inside a selected app using Windows UI Automation. The Windows installer bundles the client and its local planning service.

## Run a task

1. Install the x64 MSI from [Skyfall releases](https://github.com/mnmalali/skyfall/releases).
2. Configure a planner using the upstream engine's `FREEFALL_PROVIDER` setting and the credentials for your chosen provider.
3. Open the target app, then open **Skyfall** from Start. Enter the target process name, such as `notepad`.
4. Type your task or enter `/voice` to dictate with Windows speech recognition. Skyfall displays the recognized words before asking for permission.
5. Choose **preview** to inspect a plan or **run** to allow Skyfall to type and click in that app. Press Esc twice to stop.

The selected app's windows and accessible text go to the configured planner. Background mode supports accessibility actions and targeted input. Commands that require confirmation are declined by the console client.

## Build

On Windows x64 with Rust MSVC, the Windows SDK, .NET SDK and Python 3.13 installed, run `pwsh clients/windows/packaging/build-msi.ps1 -HostPython python`. The build prints the MSI path and SHA-256 digest.

Skyfall retains the upstream MIT license and engine package names for compatibility.
