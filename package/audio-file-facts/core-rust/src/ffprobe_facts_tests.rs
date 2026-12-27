//! Tests over the four ffprobe answers captured for the D190 invented files.

/// Import the package API under test.
use super::*;

/// What the app knows for these parser tests.
fn app() -> KnownByTheApp {
    return KnownByTheApp {
        size_bytes: Some(1_000_000),
        modified: Some("27 Dec 2026, 10:00".to_string()),
        created: None,
        duration_secs: Some(1.0),
        true_peak: "Not measured yet".to_string(),
        playback_level: "Not measured yet".to_string(),
    };
}

/// Finds one row among all groups by its heading and label.
fn find_row<'a>(
    groups: &'a [FactGroup],
    heading: &str,
    label: &str,
) -> Option<&'a FactRow> {
    for group in groups.iter() {
        if group.heading == heading {
            for row in group.rows.iter() {
                if row.label == label {
                    return Some(row);
                }
            }
        }
    }
    return None;
}

/// The captured ffprobe answer of `invented-flac-768khz.flac`.
const FLAC_768K: &str = r##"{"streams":[{"index":0,"codec_name":"flac","codec_long_name":"FLAC (Free Lossless Audio Codec)","codec_type":"audio","codec_tag_string":"[0][0][0][0]","codec_tag":"0x0000","sample_fmt":"s16","sample_rate":"768000","channels":2,"channel_layout":"stereo","bits_per_sample":0,"initial_padding":0,"r_frame_rate":"0/0","avg_frame_rate":"0/0","time_base":"1/768000","start_pts":0,"start_time":"0.000000","duration_ts":38400,"duration":"0.050000","bits_per_raw_sample":"16","extradata_size":34,"disposition":{"default":0,"dub":0,"original":0,"comment":0,"lyrics":0,"karaoke":0,"forced":0,"hearing_impaired":0,"visual_impaired":0,"clean_effects":0,"attached_pic":0,"timed_thumbnails":0,"non_diegetic":0,"captions":0,"descriptions":0,"metadata":0,"dependent":0,"still_image":0}}],"format":{"filename":"/tmp/f768.flac","nb_streams":1,"nb_programs":0,"format_name":"flac","format_long_name":"raw FLAC","start_time":"0.000000","duration":"0.050000","size":"20827","bit_rate":"3332320","probe_score":50,"tags":{"encoder":"Lavf63.16.100"}}}"##;

/// The captured ffprobe answer of `invented-ima-adpcm-3bits.wav`.
const IMA_ADPCM: &str = r##"{"streams":[{"index":0,"codec_name":"adpcm_ima_wav","codec_long_name":"ADPCM IMA WAV","codec_type":"audio","codec_tag_string":"[17][0][0][0]","codec_tag":"0x0011","sample_fmt":"s16p","sample_rate":"44100","channels":2,"bits_per_sample":4,"initial_padding":0,"r_frame_rate":"0/0","avg_frame_rate":"0/0","time_base":"1/44100","duration_ts":13230,"duration":"0.300000","bit_rate":"355224","extradata_size":2,"disposition":{"default":0,"dub":0,"original":0,"comment":0,"lyrics":0,"karaoke":0,"forced":0,"hearing_impaired":0,"visual_impaired":0,"clean_effects":0,"attached_pic":0,"timed_thumbnails":0,"non_diegetic":0,"captions":0,"descriptions":0,"metadata":0,"dependent":0,"still_image":0}}],"format":{"filename":"/tmp/fima.wav","nb_streams":1,"nb_programs":0,"format_name":"wav","format_long_name":"WAV / WAVE (Waveform Audio)","duration":"0.300000","size":"14430","bit_rate":"384800","probe_score":99,"tags":{"encoder":"Lavf63.16.100"}}}"##;

/// The captured ffprobe answer of `invented-matroska.mka`.
const MATROSKA: &str = r##"{"streams":[{"index":0,"codec_name":"flac","codec_long_name":"FLAC (Free Lossless Audio Codec)","codec_type":"audio","codec_tag_string":"[0][0][0][0]","codec_tag":"0x0000","sample_fmt":"s16","sample_rate":"44100","channels":2,"channel_layout":"stereo","bits_per_sample":0,"initial_padding":0,"r_frame_rate":"0/0","avg_frame_rate":"0/0","time_base":"1/1000","start_pts":0,"start_time":"0.000000","bits_per_raw_sample":"16","extradata_size":34,"disposition":{"default":0,"dub":0,"original":0,"comment":0,"lyrics":0,"karaoke":0,"forced":0,"hearing_impaired":0,"visual_impaired":0,"clean_effects":0,"attached_pic":0,"timed_thumbnails":0,"non_diegetic":0,"captions":0,"descriptions":0,"metadata":0,"dependent":0,"still_image":0},"tags":{"DURATION":"00:00:01.000000000"}},{"index":1,"codec_type":"attachment","codec_tag_string":"[0][0][0][0]","codec_tag":"0x0000","r_frame_rate":"0/0","avg_frame_rate":"0/0","time_base":"1/90000","start_pts":0,"start_time":"0.000000","duration_ts":90000,"duration":"1.000000","extradata_size":26,"disposition":{"default":0,"dub":0,"original":0,"comment":0,"lyrics":0,"karaoke":0,"forced":0,"hearing_impaired":0,"visual_impaired":0,"clean_effects":0,"attached_pic":0,"timed_thumbnails":0,"non_diegetic":0,"captions":0,"descriptions":0,"metadata":0,"dependent":0,"still_image":0},"tags":{"filename":"attachment-a.txt","mimetype":"text/plain"}},{"index":2,"codec_type":"attachment","codec_tag_string":"[0][0][0][0]","codec_tag":"0x0000","r_frame_rate":"0/0","avg_frame_rate":"0/0","time_base":"1/90000","start_pts":0,"start_time":"0.000000","duration_ts":90000,"duration":"1.000000","extradata_size":25,"disposition":{"default":0,"dub":0,"original":0,"comment":0,"lyrics":0,"karaoke":0,"forced":0,"hearing_impaired":0,"visual_impaired":0,"clean_effects":0,"attached_pic":0,"timed_thumbnails":0,"non_diegetic":0,"captions":0,"descriptions":0,"metadata":0,"dependent":0,"still_image":0},"tags":{"filename":"attachment-b.txt","mimetype":"text/plain"}}],"format":{"filename":"/tmp/fmkv.mka","nb_streams":3,"nb_programs":0,"format_name":"matroska,webm","format_long_name":"Matroska / WebM","start_time":"0.000000","duration":"1.000000","size":"16660","bit_rate":"133280","probe_score":100,"tags":{"title":"Invented title","ENCODER":"Lavf63.16.100"}}}"##;

/// The captured ffprobe answer of `loud-32-bit-mid-side.flac`.
const FLAC_32_BIT: &str = r##"{"streams":[{"index":0,"codec_name":"flac","codec_long_name":"FLAC (Free Lossless Audio Codec)","codec_type":"audio","codec_tag_string":"[0][0][0][0]","codec_tag":"0x0000","sample_fmt":"s32","sample_rate":"48000","channels":2,"channel_layout":"stereo","bits_per_sample":0,"initial_padding":0,"r_frame_rate":"0/0","avg_frame_rate":"0/0","time_base":"1/48000","start_pts":0,"start_time":"0.000000","duration_ts":12000,"duration":"0.250000","bits_per_raw_sample":"32","extradata_size":34,"disposition":{"default":0,"dub":0,"original":0,"comment":0,"lyrics":0,"karaoke":0,"forced":0,"hearing_impaired":0,"visual_impaired":0,"clean_effects":0,"attached_pic":0,"timed_thumbnails":0,"non_diegetic":0,"captions":0,"descriptions":0,"metadata":0,"dependent":0,"still_image":0}}],"format":{"filename":"/tmp/f32.flac","nb_streams":1,"nb_programs":0,"format_name":"flac","format_long_name":"raw FLAC","start_time":"0.000000","duration":"0.250000","size":"75723","bit_rate":"2423136","probe_score":100}}"##;

/// The 768 kHz FLAC names its format,
/// rate,
/// depth and encoder.
#[test]
fn ffprobe_json_reads_the_768khz_flac() {
    let facts = facts_from_ffprobe_json(FLAC_768K, Some("flac")).expect("it reads");
    assert!(!facts.has_moving_picture);
    assert_eq!(facts.sound_bit_rate_bps, None);
    let groups = ordered_groups(Some(&facts), &app());
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(|row| return row.value.as_str()),
        Some("FLAC, 16-bit")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Sample rate").map(|row| return row.value.as_str()),
        Some("768,000 Hz")
    );
    assert_eq!(
        find_row(&groups, "File", "Encoder").map(|row| return row.value.as_str()),
        Some("Lavf63.16.100")
    );
}

/// The IMA ADPCM WAV names its format,
/// depth and sound bit rate.
#[test]
fn ffprobe_json_reads_the_ima_adpcm_wav() {
    let facts = facts_from_ffprobe_json(IMA_ADPCM, Some("wav")).expect("it reads");
    assert_eq!(facts.sound_bit_rate_bps, Some(355_224));
    let groups = ordered_groups(Some(&facts), &app());
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(|row| return row.value.as_str()),
        Some("WAV, 4-bit")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Channels").map(|row| return row.value.as_str()),
        Some("2 (stereo)")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Bit rate").map(|row| return row.value.as_str()),
        Some("355 kbps")
    );
}

/// The Matroska file names its sound and tags and has no moving picture.
#[test]
fn ffprobe_json_reads_the_matroska_file() {
    let facts = facts_from_ffprobe_json(MATROSKA, Some("mka")).expect("it reads");
    assert!(!facts.has_moving_picture);
    let groups = ordered_groups(Some(&facts), &app());
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(|row| return row.value.as_str()),
        Some("FLAC in Matroska, 16-bit")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Sample rate").map(|row| return row.value.as_str()),
        Some("44,100 Hz")
    );
    assert_eq!(
        find_row(&groups, "", "Title").map(|row| return row.value.as_str()),
        Some("Invented title")
    );
    assert_eq!(
        find_row(&groups, "File", "Encoder").map(|row| return row.value.as_str()),
        Some("Lavf63.16.100")
    );
}

/// The 32-bit FLAC names its raw bit depth.
#[test]
fn ffprobe_json_reads_the_32_bit_flac() {
    let facts = facts_from_ffprobe_json(FLAC_32_BIT, Some("flac")).expect("it reads");
    let groups = ordered_groups(Some(&facts), &app());
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(|row| return row.value.as_str()),
        Some("FLAC, 32-bit")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Sample rate").map(|row| return row.value.as_str()),
        Some("48,000 Hz")
    );
}

/// A video stream that is not cover art is a moving picture.
#[test]
fn a_video_stream_that_is_not_attached_cover_is_a_moving_picture() {
    let text = r#"{"streams":[
        {"codec_name":"vp9","codec_type":"video","disposition":{"attached_pic":0}},
        {"codec_name":"opus","codec_type":"audio","sample_rate":"48000","channels":2}
    ],"format":{"format_name":"matroska,webm"}}"#;
    let facts = facts_from_ffprobe_json(text, Some("mka")).expect("it reads");
    assert!(facts.has_moving_picture);
    let cover = r#"{"streams":[
        {"codec_name":"mjpeg","codec_type":"video","disposition":{"attached_pic":1}},
        {"codec_name":"flac","codec_type":"audio","sample_rate":"44100","channels":2}
    ],"format":{"format_name":"matroska,webm"}}"#;
    let covered = facts_from_ffprobe_json(cover, Some("mka")).expect("it reads");
    assert!(!covered.has_moving_picture);
}

/// Nonsense or empty answers give no facts.
#[test]
fn nonsense_and_empty_answers_give_no_facts() {
    assert!(facts_from_ffprobe_json("", None).is_none());
    assert!(facts_from_ffprobe_json("{}", None).is_none());
    assert!(facts_from_ffprobe_json("not json", None).is_none());
}
