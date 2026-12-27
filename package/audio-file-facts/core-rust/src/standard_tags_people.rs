//! Standard tags placed in the people part of the list.
/// Helpers shared by the standard tag tables.
use crate::standard_tag_entry::{
    Section,
    StandardEntry,
    plain,
};
/// Import the standard tag type from symphonia.
use symphonia::core::meta::StandardTag;
/// Standard tags whose home is the people part;
/// others return `None`.
pub(crate) fn standard_tag_in_people(standard: &StandardTag) -> Option<StandardEntry> {
    return match standard {
        StandardTag::Actor(v) => plain(Section::People, "Actor", v.to_string()),
        StandardTag::Arranger(v) => plain(Section::People, "Arranger", v.to_string()),
        StandardTag::ArtDirector(v) => plain(Section::People, "Art director", v.to_string()),
        StandardTag::AssistantDirector(v) => {
            plain(Section::People, "Assistant director", v.to_string())
        }
        StandardTag::Author(v) => plain(Section::People, "Author", v.to_string()),
        StandardTag::Choregrapher(v) => plain(Section::People, "Choreographer", v.to_string()),
        StandardTag::Cinematographer(v) => plain(Section::People, "Cinematographer", v.to_string()),
        StandardTag::Composer(v) => plain(Section::People, "Composer", v.to_string()),
        StandardTag::Conductor(v) => plain(Section::People, "Conductor", v.to_string()),
        StandardTag::Coproducer(v) => plain(Section::People, "Co-producer", v.to_string()),
        StandardTag::CostumeDesigner(v) => {
            plain(Section::People, "Costume designer", v.to_string())
        }
        StandardTag::Director(v) => plain(Section::People, "Director", v.to_string()),
        StandardTag::Distributor(v) => plain(Section::Release, "Distributor", v.to_string()),
        StandardTag::EditedBy(v) => plain(Section::People, "Edited by", v.to_string()),
        StandardTag::Engineer(v) => plain(Section::People, "Engineer", v.to_string()),
        StandardTag::Ensemble(v) => plain(Section::People, "Ensemble", v.to_string()),
        StandardTag::ExecutiveProducer(v) => {
            plain(Section::People, "Executive producer", v.to_string())
        }
        StandardTag::Lyricist(v) => plain(Section::People, "Lyricist", v.to_string()),
        StandardTag::MixDj(v) => plain(Section::People, "Mix DJ", v.to_string()),
        StandardTag::MixEngineer(v) => plain(Section::People, "Mix engineer", v.to_string()),
        StandardTag::Narrator(v) => plain(Section::People, "Narrator", v.to_string()),
        StandardTag::OriginalLyricist(v) => {
            plain(Section::People, "Original lyricist", v.to_string())
        }
        StandardTag::OriginalWriter(v) => plain(Section::People, "Original writer", v.to_string()),
        StandardTag::Performer(v) => plain(Section::People, "Performer", v.to_string()),
        StandardTag::Producer(v) => plain(Section::People, "Producer", v.to_string()),
        StandardTag::ProductionDesigner(v) => {
            plain(Section::People, "Production designer", v.to_string())
        }
        StandardTag::ProductionStudio(v) => {
            plain(Section::Release, "Production studio", v.to_string())
        }
        StandardTag::Remixer(v) => plain(Section::People, "Remixer", v.to_string()),
        StandardTag::ScreenplayAuthor(v) => {
            plain(Section::People, "Screenplay author", v.to_string())
        }
        StandardTag::Script(v) => plain(Section::People, "Script", v.to_string()),
        StandardTag::Soloist(v) => plain(Section::People, "Soloist", v.to_string()),
        StandardTag::Writer(v) => plain(Section::People, "Writer", v.to_string()),
        _ => None,
    };
}
