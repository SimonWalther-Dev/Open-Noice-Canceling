# Open Noice Canceling

**Free, open-source, real-time noise cancellation for everyone.**

Open Noice Canceling aims to make clear microphone audio accessible to everyone. The project is focused on reducing unwanted background noise during calls, gaming, streaming, meetings, and recordings — without expensive subscriptions or relying on cloud processing.

> **Project status:** Early development. A first experimental Windows-oriented audio prototype is now in the repository. It is not yet a finished desktop app or a virtual microphone.

## Our vision

Good microphone quality should not depend on expensive hardware or paid software. Open Noice Canceling is being built as a free, privacy-friendly tool that helps people communicate clearly.

## Current prototype

The first prototype is written in Rust and connects the default microphone to the default audio output:

- Audio input/output through [CPAL](https://github.com/RustAudio/cpal).
- Noise suppression through [nnnoiseless](https://github.com/jneem/nnnoiseless), a Rust implementation derived from RNNoise.
- Local processing; microphone audio is not sent to a cloud service by this prototype.

**Current limitations:** The prototype currently requires 48 kHz audio and f32 input/output formats. It uses the system's default devices, has no graphical interface, and does not provide a virtual microphone. It is an engineering test, not a production-ready real-time audio driver. Use headphones while testing to avoid audio feedback.

### Run it on Windows

1. Install the Rust toolchain from [rustup.rs](https://rustup.rs/).
2. Clone this repository.
3. Open a terminal in the repository folder.
4. Run:

```powershell
cargo run --release
```

The prototype uses the default Windows microphone and playback device. Set both devices to 48 kHz in Windows sound settings if the program reports a sample-rate mismatch.

## Goals

- **Free and open source** — available to everyone under the MIT License.
- **Real-time processing** — reduce background noise while speaking.
- **Privacy first** — local audio processing, without sending microphone audio to a server.
- **Lightweight** — keep CPU and memory usage as low as reasonably possible.
- **Easy to use** — a clear interface with sensible defaults.
- **Cross-platform** — work towards support for Windows, Linux, and macOS.

## Planned features

- Background noise reduction.
- Reduction of common sounds such as fans, keyboard clicks, and room noise.
- Adjustable noise suppression strength.
- Microphone input selection.
- Processed microphone output, with virtual microphone support as a long-term goal.
- Simple audio level and processing indicators.
- Multiple languages.

The exact feature set will evolve as the project is tested and developed.

## Roadmap

The project will be developed in small, testable steps:

- [x] Choose the initial audio-processing approach.
- [ ] Build and validate a minimal real-time audio-processing prototype.
- [ ] Add microphone and output device selection.
- [ ] Add sample-rate conversion and broader device format support.
- [ ] Add adjustable noise suppression.
- [ ] Create a simple desktop interface.
- [ ] Provide a usable virtual microphone output.
- [ ] Add packaging and installation instructions.
- [ ] Expand platform support: Linux, then macOS.
- [ ] Improve performance and audio quality through testing.

## Architecture

See [docs/architecture.md](docs/architecture.md) for the initial design and platform strategy.

The audio-processing core is intended to remain separate from platform-specific device handling so Linux and macOS support can be added without rewriting the noise-suppression logic.

## Privacy

Microphone audio is sensitive. The current prototype processes audio locally on the user's device. Any future feature that would transmit audio or other sensitive data must be clearly documented.

## Contributing

Contributions, bug reports, ideas, and testing feedback are welcome.

- Open an issue to report a problem or suggest an improvement.
- Include your operating system, microphone model, and steps to reproduce audio issues when reporting bugs.
- Pull requests should focus on one change and include a clear explanation.

Please be respectful and constructive when interacting with other contributors.

## License

Open Noice Canceling is licensed under the [MIT License](LICENSE).

---

**Open Noice Canceling — Better audio. No barriers.**
