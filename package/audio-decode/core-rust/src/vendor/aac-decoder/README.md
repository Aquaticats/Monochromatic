# aac-decoder

A decoder of AAC-LC,
HE-AAC (SBR) and HE-AAC v2 (SBR and parametric stereo) to 32-bit float PCM,
written in Rust.
It is implemented from the ISO/IEC 13818-7 and 14496-3 standards alone,
and tested against the conformance streams of ISO/IEC 14496-26.

It reads ADTS frames,
or raw AAC packets with the `AudioSpecificConfig` that a container such as MP4 gives,
or with only their sampling frequency and channel configuration where none describes them.
Reading containers is left to the caller.
The input is treated as untrusted:
the decoder returns samples or an error,
and never panics.

## Usage

```toml
[dependencies]
aac-decoder = "0.0.3"
```

```rust
use aac_decoder::Decoder;
use aac_decoder::adts::Frame;

let data = std::fs::read("foobar.aac")?;
let mut rest = data.as_slice();
let mut decoder = None;
while !rest.is_empty() {
    let frame = Frame::parse(rest)?;
    let decoder = decoder.get_or_insert_with(|| Decoder::from_adts(frame.header()));
    let samples = decoder.decode_adts(&frame)?;
    // Interleaved samples at full scale 1.0, of samples.channels()
    // channels at samples.sample_rate() Hz.
    let _pcm = samples.interleaved();
    rest = &rest[frame.header().frame_length()..];
}
```

For Symphonia,
[aac-decoder-symphonia](https://github.com/StayBlue/aac-decoder/tree/main/symphonia) registers it as a decoder of AAC.

## License

Licensed under the [MIT License](LICENSE).
