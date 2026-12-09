use serde::{Deserialize, Serialize};

#[cfg(not(feature = "std"))]
use alloc::{string::String, vec::Vec};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Vmix {
    #[serde(rename = "version")]
    pub version: String,

    #[serde(rename = "edition")]
    pub edition: String,

    #[serde(rename = "preset", default)]
    pub preset: Option<String>,

    #[serde(rename = "inputs")]
    pub inputs: Inputs,

    #[serde(rename = "outputs", default)]
    pub outputs: Option<Outputs>,

    #[serde(rename = "overlays")]
    pub overlays: Overlays,

    #[serde(rename = "preview")]
    pub preview: String,

    #[serde(rename = "active")]
    pub active: String,

    #[serde(rename = "fadeToBlack", with = "xml_bool")]
    pub fade_to_black: bool,

    #[serde(rename = "transitions")]
    pub transitions: Transitions,

    #[serde(rename = "recording", with = "xml_bool")]
    pub recording: bool,

    #[serde(rename = "external", with = "xml_bool")]
    pub external: bool,

    #[serde(rename = "streaming", with = "xml_bool")]
    pub streaming: bool,

    #[serde(rename = "playList", with = "xml_bool")]
    pub play_list: bool,

    #[serde(rename = "multiCorder", with = "xml_bool")]
    pub multi_corder: bool,

    #[serde(rename = "fullscreen", with = "xml_bool")]
    pub fullscreen: bool,

    #[serde(rename = "mix", default)]
    pub mix: Vec<Mix>,

    #[serde(rename = "audio")]
    pub audio: Audio,

    #[serde(rename = "dynamic")]
    pub dynamic: Dynamic,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Audio {
    #[serde(rename = "master")]
    pub master: AudioBus,

    #[serde(rename = "busA", default)]
    pub bus_a: Option<AudioBus>,

    #[serde(rename = "busB", default)]
    pub bus_b: Option<AudioBus>,

    #[serde(rename = "busC", default)]
    pub bus_c: Option<AudioBus>,

    #[serde(rename = "busD", default)]
    pub bus_d: Option<AudioBus>,

    #[serde(rename = "busE", default)]
    pub bus_e: Option<AudioBus>,

    #[serde(rename = "busF", default)]
    pub bus_f: Option<AudioBus>,

    #[serde(rename = "busG", default)]
    pub bus_g: Option<AudioBus>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct AudioBus {
    #[serde(rename = "@volume")]
    pub volume: f64,

    #[serde(rename = "@muted", with = "xml_bool")]
    pub muted: bool,

    #[serde(rename = "@meterF1")]
    pub meter_f1: f64,

    #[serde(rename = "@meterF2")]
    pub meter_f2: f64,

    #[serde(rename = "@headphonesVolume", default)]
    pub headphones_volume: Option<f64>,

    #[serde(rename = "@solo", default, with = "xml_bool_option")]
    pub solo: Option<bool>,

    #[serde(rename = "@sendToMaster", default, with = "xml_bool_option")]
    pub send_to_master: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Dynamic {
    #[serde(rename = "input1")]
    pub input1: String,

    #[serde(rename = "input2")]
    pub input2: String,

    #[serde(rename = "input3")]
    pub input3: String,

    #[serde(rename = "input4")]
    pub input4: String,

    #[serde(rename = "value1")]
    pub value1: String,

    #[serde(rename = "value2")]
    pub value2: String,

    #[serde(rename = "value3")]
    pub value3: String,

    #[serde(rename = "value4")]
    pub value4: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Inputs {
    #[serde(rename = "input")]
    pub input: Vec<Input>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Input {
    // 属性
    #[serde(rename = "@key")]
    pub key: String,

    #[serde(rename = "@number")]
    pub number: String,

    #[serde(rename = "@type")]
    pub input_type: String,

    #[serde(rename = "@title")]
    pub title: String,

    #[serde(rename = "@shortTitle")]
    pub short_title: String,

    #[serde(rename = "@state")]
    pub state: State,

    #[serde(rename = "@position")]
    pub position: String,

    #[serde(rename = "@duration")]
    pub duration: String,

    #[serde(rename = "@loop", with = "xml_bool")]
    pub input_loop: bool,

    #[serde(rename = "@muted", default, with = "xml_bool_option")]
    pub muted: Option<bool>,

    #[serde(rename = "@volume", default)]
    pub volume: Option<f64>,

    #[serde(rename = "@balance", default)]
    pub balance: Option<f64>,

    #[serde(rename = "@solo", default, with = "xml_bool_option")]
    pub solo: Option<bool>,

    #[serde(rename = "@soloPFL", default, with = "xml_bool_option")]
    pub solo_pfl: Option<bool>,

    #[serde(rename = "@audiobusses", default)]
    pub audiobusses: Option<String>,

    #[serde(rename = "@meterF1", default)]
    pub meter_f1: Option<f64>,

    #[serde(rename = "@meterF2", default)]
    pub meter_f2: Option<f64>,

    #[serde(rename = "@gainDb", default)]
    pub gain_db: Option<f64>,

    #[serde(rename = "@selectedIndex", default)]
    pub selected_index: Option<String>,

    #[serde(rename = "@preset", default)]
    pub preset: Option<String>,

    // 子要素
    #[serde(rename = "list", default)]
    pub list: Option<List>,

    #[serde(rename = "image", default)]
    pub image: Vec<Image>,

    #[serde(rename = "replay", default)]
    pub replay: Option<Replay>,

    #[serde(rename = "overlay", default)]
    pub overlay: Vec<InputOverlay>,

    #[serde(rename = "crop", default)]
    pub crop: Option<Crop>,

    #[serde(rename = "position", default)]
    pub input_position: Option<Position>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Image {
    #[serde(rename = "index", default)]
    pub index: Option<String>,

    #[serde(rename = "name", default)]
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct List {
    #[serde(rename = "item", default)]
    pub item: Vec<ListItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct InputOverlay {
    #[serde(rename = "@index")]
    pub index: String,

    #[serde(rename = "@key")]
    pub key: String,

    #[serde(rename = "position", default)]
    pub position: Option<Position>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Position {
    #[serde(rename = "@panX", default)]
    pub pan_x: Option<String>,

    #[serde(rename = "@panY", default)]
    pub pan_y: Option<String>,

    #[serde(rename = "@zoomX", default)]
    pub zoom_x: Option<String>,

    #[serde(rename = "@zoomY", default)]
    pub zoom_y: Option<String>,

    #[serde(rename = "@x", default)]
    pub x: Option<String>,

    #[serde(rename = "@y", default)]
    pub y: Option<String>,

    #[serde(rename = "@width", default)]
    pub width: Option<String>,

    #[serde(rename = "@height", default)]
    pub height: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Replay {
    // 子要素
    #[serde(rename = "timecode", default)]
    pub timecode: String,

    #[serde(rename = "timecodeA", default)]
    pub timecode_a: String,

    #[serde(rename = "timecodeB", default)]
    pub timecode_b: String,

    /// Last available frame, same position as the `ReplayJumpToNow` shortcut.
    /// Only present in the `ReplayAPI` response.
    #[serde(rename = "nowTimecode", default)]
    pub now_timecode: Option<String>,

    /// Per-channel playback state. v30 reports one entry per active channel.
    #[serde(rename = "channel", default)]
    pub channel: Vec<ReplayChannel>,

    /// Camera angles with their sync offset in frames.
    #[serde(rename = "camera", default)]
    pub cameras: Vec<ReplayCamera>,

    // 属性
    #[serde(rename = "@live", default)]
    pub live: Option<String>,

    #[serde(rename = "@recording", default)]
    pub recording: Option<String>,

    #[serde(rename = "@channelMode", default)]
    pub channel_mode: String,

    #[serde(rename = "@events", default)]
    pub events: String,

    #[serde(rename = "@eventsA", default)]
    pub events_a: String,

    #[serde(rename = "@eventsB", default)]
    pub events_b: String,

    #[serde(rename = "@camera", default)]
    pub camera: Option<String>,

    #[serde(rename = "@cameraA", default)]
    pub camera_a: String,

    #[serde(rename = "@cameraB", default)]
    pub camera_b: String,

    #[serde(rename = "@speed", default)]
    pub speed: String,

    #[serde(rename = "@speedA", default)]
    pub speed_a: String,

    #[serde(rename = "@speedB", default)]
    pub speed_b: String,
}

/// One replay channel (`<channel name="A">`) inside a `<replay>` element.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ReplayChannel {
    #[serde(rename = "@name")]
    pub name: String,

    #[serde(rename = "events", default)]
    pub events: String,

    #[serde(rename = "playing", default, with = "xml_bool_option")]
    pub playing: Option<bool>,

    #[serde(rename = "camera", default)]
    pub camera: Option<String>,

    #[serde(rename = "clips", default)]
    pub clips: Option<String>,

    #[serde(rename = "remaining", default)]
    pub remaining: Option<String>,

    #[serde(rename = "id", default)]
    pub id: Option<String>,

    #[serde(rename = "in", default)]
    pub in_point: Option<String>,

    #[serde(rename = "out", default)]
    pub out_point: Option<String>,

    #[serde(rename = "timecode", default)]
    pub timecode: Option<String>,

    #[serde(rename = "speed", default)]
    pub speed: Option<String>,

    #[serde(rename = "tag", default)]
    pub tag: Option<String>,
}

/// One camera angle of a Replay session
/// (`<camera number="1" syncFrames="0"/>`).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ReplayCamera {
    #[serde(rename = "@number")]
    pub number: String,

    /// Offset applied to this angle when it is synchronised.
    #[serde(rename = "@syncFrames", default)]
    pub sync_frames: Option<String>,
}

/// Root element of the Replay Events API (`<events>`).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ReplayEvents {
    #[serde(rename = "list", default)]
    pub list: Vec<ReplayEventList>,
}

/// One event list (`<list number="1" name="">`). v30 exposes 20 lists.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ReplayEventList {
    #[serde(rename = "@number", default)]
    pub number: String,

    #[serde(rename = "@name", default)]
    pub name: String,

    #[serde(rename = "event", default)]
    pub event: Vec<ReplayEvent>,
}

/// A single replay event. The number of `description` / `selected_angles`
/// entries equals the active number of camera angles.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ReplayEvent {
    #[serde(rename = "inPoint", default)]
    pub in_point: String,

    #[serde(rename = "outPoint", default)]
    pub out_point: String,

    #[serde(rename = "description", default)]
    pub description: Vec<String>,

    #[serde(rename = "selectedAngles", default, with = "xml_bool_vec")]
    pub selected_angles: Vec<bool>,

    /// Shortened event number (`2` for `0002`).
    #[serde(rename = "id", default)]
    pub id: String,

    /// Playback speed percentage, or `-1` for "last/current speed".
    #[serde(rename = "speed", default)]
    pub speed: String,
}

impl Replay {
    /// Channel by name (`"A"`, `"B"`, ...).
    pub fn channel_by_name(&self, name: &str) -> Option<&ReplayChannel> {
        self.channel.iter().find(|channel| channel.name == name)
    }
}

impl ReplayEvents {
    /// Every event across every list, in reference order.
    pub fn events(&self) -> impl Iterator<Item = &ReplayEvent> {
        self.list.iter().flat_map(|list| list.event.iter())
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Overlays {
    #[serde(rename = "overlay")]
    pub overlay: Vec<OverlaysOverlay>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct OverlaysOverlay {
    #[serde(rename = "@number")]
    pub number: String,

    #[serde(rename = "$value", default)]
    pub input: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Transitions {
    #[serde(rename = "transition")]
    pub transition: Vec<Transition>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Transition {
    #[serde(rename = "@number")]
    pub number: String,

    #[serde(rename = "@effect")]
    pub effect: String,

    #[serde(rename = "@duration")]
    pub duration: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ListItem {
    #[serde(rename = "@enabled", default)]
    pub enabled: Option<String>,
    #[serde(rename = "@selected", default)]
    pub selected: Option<String>,
    #[serde(rename = "@index", default)]
    pub index: Option<String>,
    #[serde(rename = "$value", default)]
    pub text: Option<String>,
}

// Custom deserializer for XML boolean values
mod xml_bool {
    use serde::{Deserialize, Deserializer, Serializer};

    #[cfg(not(feature = "std"))]
    use alloc::{format, string::String};

    pub fn serialize<S>(value: &bool, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let s = if *value { "True" } else { "False" };
        serializer.serialize_str(s)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<bool, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "True" => Ok(true),
            "False" => Ok(false),
            _ => Err(serde::de::Error::custom(format!(
                "Invalid boolean value: {}",
                s
            ))),
        }
    }
}

// Custom deserializer for optional XML boolean values
mod xml_bool_option {
    use serde::{Deserialize, Deserializer, Serializer};

    #[cfg(not(feature = "std"))]
    use alloc::{format, string::String};

    pub fn serialize<S>(value: &Option<bool>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match value {
            Some(b) => {
                let s = if *b { "True" } else { "False" };
                serializer.serialize_str(s)
            }
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<bool>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let opt = Option::<String>::deserialize(deserializer)?;
        match opt {
            Some(s) => match s.as_str() {
                "True" => Ok(Some(true)),
                "False" => Ok(Some(false)),
                _ => Err(serde::de::Error::custom(format!(
                    "Invalid boolean value: {}",
                    s
                ))),
            },
            None => Ok(None),
        }
    }
}

// Custom (de)serializer for repeated XML boolean elements such as
// `<selectedAngles>True</selectedAngles>`.
mod xml_bool_vec {
    use serde::{Deserialize, Deserializer, Serializer};

    #[cfg(not(feature = "std"))]
    use alloc::{format, string::String, vec::Vec};

    pub fn serialize<S>(value: &[bool], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(
            value
                .iter()
                .map(|item| if *item { "True" } else { "False" }),
        )
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<bool>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = Vec::<String>::deserialize(deserializer)?;
        raw.into_iter()
            .map(|value| match value.trim() {
                "True" | "true" => Ok(true),
                "False" | "false" => Ok(false),
                other => Err(serde::de::Error::custom(format!(
                    "Invalid boolean value: {}",
                    other
                ))),
            })
            .collect()
    }
}

// Outputs structure
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Outputs {
    #[serde(rename = "output", default)]
    pub output: Vec<Output>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Output {
    #[serde(rename = "@type")]
    pub output_type: String,
    #[serde(rename = "@number")]
    pub number: String,
    #[serde(rename = "@source")]
    pub source: String,
    #[serde(rename = "@external", default)]
    pub external: Option<String>,
    #[serde(rename = "@ndi", default)]
    pub ndi: Option<String>,
    /// OMT output flag. v30 added OMT outputs alongside NDI.
    #[serde(rename = "@omt", default)]
    pub omt: Option<String>,
    #[serde(rename = "@mix", default)]
    pub mix: Option<String>,
    #[serde(rename = "@inputNumber", default)]
    pub input_number: Option<String>,
}

// Mix structure
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Mix {
    #[serde(rename = "@number")]
    pub number: String,
    #[serde(rename = "preview")]
    pub preview: String,
    #[serde(rename = "active")]
    pub active: String,
}

// Crop structure for inputs
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Crop {
    #[serde(rename = "@X1")]
    pub x1: String,
    #[serde(rename = "@Y1")]
    pub y1: String,
    #[serde(rename = "@X2")]
    pub x2: String,
    #[serde(rename = "@Y2")]
    pub y2: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum State {
    #[serde(rename = "Paused")]
    Paused,

    #[serde(rename = "Running")]
    Running,

    #[serde(rename = "Completed")]
    Completed,
}

#[cfg(all(test, feature = "xml"))]
mod tests {
    use super::*;
    use quick_xml::de::from_str;

    /// Live capture from vMix 30.0.0.25 Pro (`GET /api/`).
    const V30_STATE: &str = include_str!("../tests/fixtures/v30_state.xml");
    /// Live capture with a Replay input (`GET /api/`).
    const V30_STATE_REPLAY: &str = include_str!("../tests/fixtures/v30_state_replay.xml");
    /// Live capture from `GET /ReplayAPI/`.
    const V30_REPLAY_API: &str = include_str!("../tests/fixtures/v30_replay_api.xml");
    /// Live capture from `GET /ReplayEventsAPI/` (no events recorded yet).
    const V30_REPLAY_EVENTS_API: &str = include_str!("../tests/fixtures/v30_replay_events_api.xml");
    /// Shape of `<events>` once events exist, per the v30 help reference.
    const V30_REPLAY_EVENTS_POPULATED: &str =
        include_str!("../tests/fixtures/v30_replay_events_populated.xml");

    #[test]
    fn parses_overlays_1_through_16_with_active_input() {
        let xml = r#"<overlays>
            <overlay number="1" />
            <overlay number="2" />
            <overlay number="3" />
            <overlay number="4" />
            <overlay number="5">2</overlay>
            <overlay number="6" />
            <overlay number="7" />
            <overlay number="8">5</overlay>
            <overlay number="9" />
            <overlay number="10" />
            <overlay number="11" />
            <overlay number="12" />
            <overlay number="13" />
            <overlay number="14" />
            <overlay number="15" />
            <overlay number="16" />
        </overlays>"#;

        let overlays: Overlays = from_str(xml).expect("overlays should parse");
        assert_eq!(overlays.overlay.len(), 16);
        assert_eq!(overlays.overlay[0].number, "1");
        assert!(
            overlays.overlay[0]
                .input
                .as_deref()
                .unwrap_or("")
                .is_empty()
        );
        assert_eq!(overlays.overlay[4].number, "5");
        assert_eq!(overlays.overlay[4].input.as_deref(), Some("2"));
        assert_eq!(overlays.overlay[7].number, "8");
        assert_eq!(overlays.overlay[7].input.as_deref(), Some("5"));
        assert_eq!(overlays.overlay[15].number, "16");
    }

    #[test]
    fn parses_v30_state_with_eight_outputs_and_omt() {
        let vmix: Vmix = from_str(V30_STATE).expect("v30 state should parse");
        assert_eq!(vmix.version, "30.0.0.25");
        assert_eq!(vmix.edition, "Pro");
        assert_eq!(vmix.inputs.input.len(), 2);
        assert_eq!(vmix.overlays.overlay.len(), 16);

        let outputs = vmix.outputs.expect("outputs");
        assert_eq!(outputs.output.len(), 10);
        let numbered: Vec<&Output> = outputs
            .output
            .iter()
            .filter(|output| output.output_type == "output")
            .collect();
        assert_eq!(numbered.len(), 8);
        assert_eq!(numbered[7].number, "8");
        // v30 gained OMT outputs next to NDI.
        assert_eq!(numbered[0].ndi.as_deref(), Some("True"));
        assert_eq!(numbered[0].omt.as_deref(), Some("True"));
        assert_eq!(numbered[7].omt, None);

        let fullscreen: Vec<&Output> = outputs
            .output
            .iter()
            .filter(|output| output.output_type == "fullscreen")
            .collect();
        assert_eq!(fullscreen.len(), 2);
        assert_eq!(fullscreen[0].source, "MultiView");
    }

    #[test]
    fn parses_v30_replay_input_from_state() {
        let vmix: Vmix = from_str(V30_STATE_REPLAY).expect("v30 replay state should parse");
        assert_eq!(vmix.inputs.input.len(), 2);

        let replay_input = &vmix.inputs.input[0];
        assert_eq!(replay_input.input_type, "Replay");
        assert_eq!(replay_input.short_title, "20260928_TEST");
        let replay = replay_input.replay.as_ref().expect("replay child");
        assert_eq!(replay.channel_mode, "AB");
        assert_eq!(replay.camera.as_deref(), Some("1"));
        // AB mode but only channel A is recording.
        assert_eq!(replay.channel.len(), 1);
        let channel = replay.channel_by_name("A").expect("channel A");
        assert_eq!(channel.playing, Some(false));
        assert_eq!(channel.timecode.as_deref(), Some("00:00:00.00"));
        assert_eq!(channel.speed.as_deref(), Some("100%"));
        assert!(replay_timecode_is_empty(&replay.timecode));

        let preview_input = &vmix.inputs.input[1];
        assert_eq!(preview_input.input_type, "ReplayPreview");
        assert!(preview_input.replay.is_none());
    }

    fn replay_timecode_is_empty(timecode: &str) -> bool {
        timecode == "0001-01-01T00:00:00.000"
    }

    #[test]
    fn parses_replay_api_document() {
        let replay: Replay = from_str(V30_REPLAY_API).expect("replay api should parse");
        assert_eq!(replay.live.as_deref(), Some("False"));
        assert_eq!(replay.recording.as_deref(), Some("False"));
        assert_eq!(replay.events, "1");
        assert_eq!(replay.camera_a, "1");
        assert_eq!(replay.camera_b, "1");
        assert_eq!(replay.speed, "1");
        assert!(replay.now_timecode.is_none());
        assert_eq!(replay.channel.len(), 1);

        let channel = replay.channel_by_name("A").expect("channel A");
        assert_eq!(channel.events, "1");
        assert_eq!(channel.camera.as_deref(), Some("1"));
        assert_eq!(channel.playing, Some(false));
        assert!(channel.id.as_deref().unwrap_or("").is_empty());
        assert!(channel.tag.as_deref().unwrap_or("").is_empty());
    }

    #[test]
    fn parses_replay_api_with_now_timecode_and_two_channels() {
        // Extra elements only appear while recording; the model must not choke on them.
        let xml = r#"<replay live="True" recording="True" channelMode="AB" events="3" eventsA="2" eventsB="1" camera="2" cameraA="2" cameraB="1" speed="0.5" speedA="1" speedB="1">
            <timecode>2026-11-24T02:10:23.039</timecode>
            <timecodeA>2026-11-24T02:10:23.039</timecodeA>
            <timecodeB>2026-11-24T02:10:20.039</timecodeB>
            <nowTimecode>2026-12-02T00:48:12.478</nowTimecode>
            <channel name="A"><events>2</events><playing>True</playing><camera>2</camera><clips>01/01</clips><remaining>00:00.80</remaining><id>0002</id><in>+00:02.28</in><out>+00:01.48</out><timecode>02:10:23.03</timecode><speed>100%</speed><tag>-</tag></channel>
            <channel name="B"><events>1</events><playing>False</playing><camera>1</camera><clips /><remaining /><id /><in /><out /><timecode>00:00:00.00</timecode><speed>100%</speed><tag /></channel>
            <camera number="1" syncFrames="0" />
            <camera number="2" syncFrames="4" />
            <camera number="3" syncFrames="0" />
        </replay>"#;

        let replay: Replay = from_str(xml).expect("recording replay should parse");
        assert_eq!(
            replay.now_timecode.as_deref(),
            Some("2026-12-02T00:48:12.478")
        );
        assert_eq!(replay.channel.len(), 2);
        let channel_a = replay.channel_by_name("A").expect("channel A");
        assert_eq!(channel_a.playing, Some(true));
        assert_eq!(channel_a.id.as_deref(), Some("0002"));
        assert_eq!(channel_a.in_point.as_deref(), Some("+00:02.28"));
        assert_eq!(channel_b_clips(&replay), Some(""));
        assert_eq!(replay.cameras.len(), 3);
        assert_eq!(replay.cameras[1].number, "2");
        assert_eq!(replay.cameras[1].sync_frames.as_deref(), Some("4"));
    }

    fn channel_b_clips(replay: &Replay) -> Option<&str> {
        replay
            .channel_by_name("B")
            .and_then(|channel| channel.clips.as_deref())
    }

    #[test]
    fn parses_replay_events_api_document() {
        let events: ReplayEvents =
            from_str(V30_REPLAY_EVENTS_API).expect("replay events api should parse");
        assert_eq!(events.list.len(), 20);
        assert_eq!(events.list[0].number, "1");
        assert_eq!(events.list[19].number, "20");
        assert_eq!(events.events().count(), 0);
    }

    #[test]
    fn parses_replay_events_with_events() {
        let events: ReplayEvents =
            from_str(V30_REPLAY_EVENTS_POPULATED).expect("populated events should parse");
        assert_eq!(events.list.len(), 3);
        assert_eq!(events.list[0].name, "List 1");
        assert_eq!(events.events().count(), 2);

        let first = events.events().next().unwrap();
        assert_eq!(first.id, "2");
        assert_eq!(first.in_point, "17:03:03.00");
        assert_eq!(first.out_point, "17:03:19.35");
        assert_eq!(first.description.len(), 3);
        assert_eq!(first.description[2], "Air Balloons");
        assert_eq!(first.selected_angles, vec![false, false, true]);
        // -1 means "same as last/current speed".
        assert_eq!(first.speed, "-1");

        let second = events.events().nth(1).unwrap();
        assert_eq!(second.id, "0");
        assert_eq!(second.selected_angles, vec![false, true, false]);
        assert_eq!(second.speed, "50");
    }
}
