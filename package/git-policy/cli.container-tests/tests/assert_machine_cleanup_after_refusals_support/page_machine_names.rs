//! Reading the machine-name-shaped words of a documentation page.

/// Every word of one page shaped as a machine's name.
///
/// The page is scanned once for runs of name characters,
/// and a run is kept when it ends with the `-r` marker and at least one digit.
pub fn machine_names_in_page(text: &str) -> Vec<String> {
    let characters: Vec<char> = text.chars().collect();
    let mut names: Vec<String> = Vec::new();
    let mut index: usize = 0;
    while index < characters.len() {
        if !is_name_character(characters[index]) {
            index += 1;
            continue;
        }
        let start: usize = index;
        while index < characters.len() && is_name_character(characters[index]) {
            index += 1;
        }
        let word: String = characters[start..index].iter().collect();
        if carries_a_machine_counter(word.as_str()) {
            names.push(word);
        }
    }
    return names;
}

fn is_name_character(character: char) -> bool {
    return character.is_ascii_alphanumeric()
        || character == '_'
        || character == '<'
        || character == '>'
        || character == '-';
}

fn carries_a_machine_counter(word: &str) -> bool {
    let characters: Vec<char> = word.chars().collect();
    let mut counter_length: usize = 0;
    for character in characters.iter().rev() {
        if !character.is_ascii_digit() {
            break;
        }
        counter_length += 1;
    }
    if counter_length == 0 || counter_length == characters.len() {
        return false;
    }
    let counter_start: usize = characters.len() - counter_length;
    if counter_start < 2 {
        return false;
    }
    return characters[counter_start - 2] == '-' && characters[counter_start - 1] == 'r';
}
