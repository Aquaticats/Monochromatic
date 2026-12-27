//! Standard tags placed in the people part of the list.
/// Helpers shared by the standard tag tables.
use crate::standard_tag_entry::{
    Part,
    Section,
    StandardEntry,
    content_advisory_text,
    entry,
    yes_no,
};
/// Standard tags whose home is the people part;
/// others return `None`.
pub(crate) fn standard_tag_in_people(
    standard: &symphonia::core::meta::StandardTag,
) -> Option<StandardEntry> {
    return match standard {
        symphonia::core::meta::StandardTag::Actor(v) => Some(entry(Section::People, "Actor", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Arranger(v) => Some(entry(Section::People, "Arranger", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::ArtDirector(v) => Some(entry(Section::People, "Art director", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::AssistantDirector(v) => Some(entry(Section::People, "Assistant director", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Author(v) => Some(entry(Section::People, "Author", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Choregrapher(v) => Some(entry(Section::People, "Choreographer", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Cinematographer(v) => Some(entry(Section::People, "Cinematographer", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Composer(v) => Some(entry(Section::People, "Composer", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Conductor(v) => Some(entry(Section::People, "Conductor", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Coproducer(v) => Some(entry(Section::People, "Co-producer", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::CostumeDesigner(v) => Some(entry(Section::People, "Costume designer", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Director(v) => Some(entry(Section::People, "Director", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Distributor(v) => Some(entry(Section::People, "Distributor", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::EditedBy(v) => Some(entry(Section::People, "Edited by", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Engineer(v) => Some(entry(Section::People, "Engineer", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Ensemble(v) => Some(entry(Section::People, "Ensemble", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::ExecutiveProducer(v) => Some(entry(Section::People, "Executive producer", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Lyricist(v) => Some(entry(Section::People, "Lyricist", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::MixDj(v) => Some(entry(Section::People, "Mix DJ", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::MixEngineer(v) => Some(entry(Section::People, "Mix engineer", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Narrator(v) => Some(entry(Section::People, "Narrator", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::OriginalLyricist(v) => Some(entry(Section::People, "Original lyricist", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::OriginalWriter(v) => Some(entry(Section::People, "Original writer", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Performer(v) => Some(entry(Section::People, "Performer", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Producer(v) => Some(entry(Section::People, "Producer", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::ProductionDesigner(v) => Some(entry(Section::People, "Production designer", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::ProductionStudio(v) => Some(entry(Section::People, "Production studio", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Remixer(v) => Some(entry(Section::People, "Remixer", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::ScreenplayAuthor(v) => Some(entry(Section::People, "Screenplay author", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Script(v) => Some(entry(Section::People, "Script", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Soloist(v) => Some(entry(Section::People, "Soloist", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Writer(v) => Some(entry(Section::People, "Writer", v.to_string(), false, Part::Plain)),
        _ => None,
    };
}
