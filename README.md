# Open Noice Canceling

**Free, open-source, real-time noise cancellation for everyone.**

Open Noice Canceling aims to make clear microphone audio accessible to everyone. It reduces unwanted background noise locally during calls, gaming, streaming, meetings, and recordings — without subscriptions or cloud processing.

> **Project status:** Early development. The desktop app and experimental audio-processing engine are being prepared for Windows, Linux, and macOS. Cross-platform CI builds have been added; each platform still needs successful build and real-device testing. This is not yet a production-ready virtual microphone.

## Desktop interface

The application is built with Rust and egui. It includes:

- A refreshed desktop dashboard with a live microphone input meter and animated audio visualizer.
- Session timer and a Space-key shortcut to start or stop processing.
- Visualizer toggle and reduced-motion setting.
- A desktop dashboard to start and stop the experimental audio-processing engine.
- Settings with dark and light appearance.
- Nine interface languages: English, German, Spanish, French, Italian, Dutch, Polish, Portuguese, and Turkish.
- A donation menu with PayPal and Ko-fi links.
- Local audio processing; microphone audio is not sent to a cloud service.

## Current audio prototype

- Audio input/output through [CPAL](https://github.com/RustAudio/cpal).
- Noise suppression through [nnnoiseless](https://github.com/jneem/nnnoiseless), a Rust implementation derived from RNNoise.
- Uses the system's default microphone and output device.
- Currently requires both devices to expose 48 kHz f32 audio.

**Limitations:** Device selection, sample-rate conversion, configurable suppression strength, and virtual microphone output are not implemented yet. This is an experimental audio pipeline, not a finished audio driver. Use headphones while testing to avoid feedback.

## Downloads and platform builds

GitHub Actions now builds separate packages for:

- **Windows x64** — `Open-Noice-Canceling-Windows-x64.zip`
- **Linux x64** — `Open-Noice-Canceling-Linux-x64.tar.gz`
- **macOS Intel x64** — `Open-Noice-Canceling-macOS-Intel-x64.zip`

To download a build:

1. Open the [Actions page](https://github.com/SimonWalther-Dev/Open-Noice-Canceling/actions).
2. Select the latest successful **Cross-platform Builds** run.
3. Download the artifact matching your operating system.
4. Extract the archive and run the executable inside.

Artifacts are currently retained for 30 days. These are CI build packages, not signed installers. macOS and Linux still need testing on real devices before they can be considered fully supported. Tagged releases and installers will be added later.

## Run from source

Install the stable Rust toolchain from [rustup.rs](https://rustup.rs/), clone the repository, then run:

```sh
cargo run --release
```

### Linux build dependencies

On Ubuntu/Debian, install the native audio and graphics development libraries before building:

```sh
sudo apt-get update
sudo apt-get install -y pkg-config libasound2-dev libx11-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev
```

### Audio notes

The current prototype uses the system's default microphone and output device. Both currently need to expose 48 kHz f32 audio. On macOS, grant microphone access to the terminal or app used to launch the program. If startup reports an unsupported audio format, change the device format where your operating system allows it.

## Roadmap

- [x] Initial Rust audio-processing prototype using RNNoise
- [x] Desktop dashboard
- [x] Start/stop controls for the experimental audio engine
- [x] Live microphone input-level meter and animated visualizer
- [x] Session timer and Space-key start/stop shortcut
- [x] Visualizer toggle and reduced-motion option
- [x] Dark and light themes
- [x] Nine interface languages
- [x] Donation menu
- [x] Automated Windows x64 build
- [x] Linux x64 and macOS Intel x64 CI build targets added
- [ ] Verify Linux and macOS builds and test on physical devices
- [ ] Microphone and output device selection
- [ ] Sample-rate conversion and broader device format support
- [ ] Adjustable noise suppression strength
- [ ] More robust, low-latency audio buffering
- [ ] Virtual microphone output
- [ ] Native Linux/macOS audio testing and platform-specific packaging
- [ ] Installers and signed releases

## Privacy

Microphone audio is processed locally on the user's device. The application does not require an account and does not upload microphone audio. Any future feature that transmits audio or other sensitive data must be clearly documented.

## Contributing

Contributions, bug reports, ideas, and testing feedback are welcome. Please include your operating system, microphone model, and steps to reproduce audio issues when reporting bugs.

## Support the project

Open Noice Canceling is free and open source. If the project is useful to you, you can optionally support development:

- [Donate with PayPal](https://www.paypal.me/SimonWaltherDev)
- [Support on Ko-fi](https://ko-fi.com/simonwaltherdev)

Donations are optional. The application will remain free.

## License

Open Noice Canceling is licensed under the [MIT License](LICENSE).

---

**Open Noice Canceling — Better audio. No barriers.**
