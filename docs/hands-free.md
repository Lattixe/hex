# Hands-free

Labs › Hands-free is an optional open microphone for Windows. It is off by
default, so push-to-talk is unchanged until you turn the lab on.

Hex keeps the microphone open. Voice activity cuts each phrase after a short
silence, and the dictation model you already use (Parakeet Unified English,
on the one model thread) transcribes that clip. The wake word is matched on
that transcript. There is no second keyword model.

## Turn it on

1. Open Hex and go to Labs › Hands-free. It is listed on Windows only.
2. Leave the wake word as `speak`, or type another. Clear it to paste every
   phrase.
3. Press Enter stays on, so a chat line is sent after the paste. Turn it off
   to paste without sending.
4. Turn the lab on. Dictation is still push-to-talk until you arm hands-free.
5. Press **Ctrl+Shift+H** to arm it. Press **Ctrl+Shift+H** or **Esc** to
   disarm. While it is armed, Esc is consumed by Hex and does not reach the
   game.

Say the wake word, then the phrase, then pause. With the default wake word,
“speak bank” pastes `bank` and presses Enter. “speaking” does not count: the
wake word has to be the first whole word or words.

The tray says **Hands-free armed** while it waits and **Hands-free listening**
while you talk. The overlay stays up in its hands-free look until you disarm.
Push-to-talk still works while it is armed; hands-free waits until that
capture finishes.

Silence is `labs.hands_free_silence_ms` (200 to 3000, default 700):

```sh
hex settings set labs.hands_free true
hex settings set labs.hands_free_wake_word speak
hex settings set labs.hands_free_press_enter true
hex settings set labs.hands_free_silence_ms 700
```

## Side by side with an installed Hex

The Windows installer replaces an installed Hex of the same or an older
version and both use `%APPDATA%\hex` (and `%LOCALAPPDATA%\hex` for models).
The app id stays `anomaly.hex`, and a second process with that data folder
yields to the one already running. Do not run the installer over a Hex you
want to keep, including 3.4.0.

Run the bare executable from the test artifact instead, with its own data
folder. `HEX_APPLICATION_SUPPORT_DIR` puts settings, models, and logs in that
folder, and Windows gives that folder its own instance event so it does not
signal the installed Hex:

```bat
set HEX_APPLICATION_SUPPORT_DIR=%APPDATA%\hex-hands-free
start "" "%~dp0hex-<version>-windows-x64.exe"
```

`<version>` is the version in `Cargo.toml` (3.7.0 on this branch).

Quit one of them before dictating. They can both be running, and they will
contend for the microphone and for Ctrl+Shift+H.

## Windows build

Pushes to this branch run [Test builds](https://github.com/Lattixe/hex/actions/workflows/test-builds.yml)
(`.github/workflows/test-builds.yml`). The run is unsigned and does not
publish a release. Sign in to GitHub and download:

- `hex-test-<commit>-windows-installers` — `hex-setup-<version>-windows-x64.exe` (and ARM64)
- `hex-test-<commit>-windows-x86_64` — bare `hex-<version>-windows-x64.exe`

Use the bare x64 executable with the command above. SmartScreen warns on an
unsigned file: More info, then Run anyway. Smart App Control can block the
installer; the bare executable is the side-by-side path.

To build on a Windows machine instead, follow [Windows](windows.md): install
the prerequisites, then from the repository root:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\setup-windows.ps1
cargo build --release --locked --bin hex
```

The binary is `target\release\hex.exe`. The same environment variable selects
its data folder. An installer is produced by the Test builds workflow
(`windows-installers.yml`), not by `cargo build`. x64 needs the Vulkan SDK,
which that setup script installs.

x64 Windows runs the speech model through Vulkan. A GeForce RTX 2080 Ti is
used when its Vulkan driver is installed. This build does not add a CUDA
backend.

## Limits

- The listener is Windows-only. macOS and Linux builds keep the setting and
  ignore it.
- Endpointing is an energy meter, not a neural voice-activity model. A loud
  game in the microphone can hold a phrase open until the 20 second cap, or
  start extra clips. Clips that do not lead with the wake word are dropped
  after transcription, so they are not pasted.
- The wake word has to be the first words. “hey speak hello” is ignored when
  the wake word is “speak”.
- One phrase is transcribed at a time. A second phrase that ends while that
  runs is kept and pasted next. Further ones replace that held phrase.
- Copy dictation only does not apply to these pastes: the line is pasted, and
  Enter follows when Press Enter is on. The paste does not join the previous
  dictation.
- Output processing (filler words, style, and the rest) still runs, as it
  does for push-to-talk.
- While hands-free is armed, Esc does not reach the focused game.
- The completion chime is skipped so the open microphone does not hear it.
