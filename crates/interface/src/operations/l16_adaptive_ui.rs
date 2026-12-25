#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NextEdit {
    MirrorPart,
    JoinParts,
    AlignToActiveX,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextEditSuggestion {
    pub edit: NextEdit,
    pub label: &'static str,
    pub preview_description: String,
}

pub fn suggest_next_edits_for_selection(selected_part_names: &[&str]) -> Vec<NextEditSuggestion> {
    let mut out = Vec::new();

    if let [only] = selected_part_names {
        let name = only.to_ascii_lowercase();

        if name.contains("left") || name.contains("right") || name.ends_with(".l") || name.ends_with(".r") {
            out.push(NextEditSuggestion {
                edit: NextEdit::MirrorPart,
                label: "Mirror Matching Side",
                preview_description: format!("Mirror '{only}' across X=0"),
            });
        }
    } else if selected_part_names.len() >= 2 {
        out.push(NextEditSuggestion {
            edit: NextEdit::JoinParts,
            label: "Join Selected",
            preview_description: format!("Join {} selected parts", selected_part_names.len()),
        });
        out.push(NextEditSuggestion {
            edit: NextEdit::AlignToActiveX,
            label: "Align Centres on Active X",
            preview_description: "Move the selected centres to the active object’s X coordinate".to_owned(),
        });
    }

    out
}
