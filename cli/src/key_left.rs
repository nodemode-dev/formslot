use formslot_core::keys::Place;

/// The command that deletes the saved Anthropic key, as `setup --remove` names it.
pub const REMOVE_COMMAND: &str = "formslot key remove anthropic";

/// What `setup --remove` says at the start when the key is in the system password store, which removal never touches.
pub fn notice(place: Option<Place>) -> Option<String> {
    (place == Some(Place::System)).then(|| {
        format!(
            "Your Anthropic key, saved with `formslot key set`, is still stored in the system password store, and removing formslot leaves it there because it is yours. \
To delete it, run `{REMOVE_COMMAND}` before step 4 removes the program, or afterwards from the folder you downloaded formslot into. \
You can also delete the entry named formslot in the system's password manager."
        )
    })
}

/// The summary line for a key that is still saved once removal is over; `file_left` says whether the key file is still on disk.
pub fn kept(place: Option<Place>, file_left: bool) -> Option<String> {
    match place {
        Some(Place::System) => Some(format!("your Anthropic key in the system password store (delete it with `{REMOVE_COMMAND}`)")),
        Some(Place::File) if file_left => Some(format!("your Anthropic key, in a file in the data folder (delete it with `{REMOVE_COMMAND}`)")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notice_says_the_system_key_is_still_stored_and_how_to_delete_it() {
        let text = notice(Some(Place::System)).expect("a notice for a key in the system password store");
        assert!(text.contains("still stored in the system password store"));
        assert!(text.contains("`formslot key remove anthropic`"));
        assert!(text.contains("before step 4"));
        assert!(text.contains("afterwards from the folder you downloaded formslot into"));
    }

    #[test]
    fn notice_is_quiet_without_a_system_key() {
        assert_eq!(notice(None), None);
        assert_eq!(notice(Some(Place::File)), None);
    }

    #[test]
    fn kept_names_the_system_key_whatever_happened_to_the_data_folder() {
        for file_left in [true, false] {
            let line = kept(Some(Place::System), file_left).expect("a kept line");
            assert!(line.contains("system password store"));
            assert!(line.contains(REMOVE_COMMAND));
        }
    }

    #[test]
    fn kept_names_a_key_file_only_while_it_is_on_disk() {
        assert!(kept(Some(Place::File), true).is_some_and(|line| line.contains("a file in the data folder")));
        assert_eq!(kept(Some(Place::File), false), None);
        assert_eq!(kept(None, true), None);
    }
}
