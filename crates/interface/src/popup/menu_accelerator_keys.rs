use crate::popup::menu_list_spec::MenuRow;

const LETTER_COUNT: u32 = 26;

fn letter_bit(letter: char) -> Option<u32> {
    let lowered = letter.to_ascii_lowercase();

    lowered.is_ascii_lowercase().then(|| 1 << (u32::from(lowered) - u32::from('a')))
}

fn is_accelerated(row: &MenuRow) -> bool {
    !row.heading && !row.label.is_empty()
}

fn first_free_letter(label: &str, taken_mask: u32, initials_only: bool) -> Option<usize> {
    let letters: Vec<char> = label.chars().collect();
    let mut offset = 0;

    while offset < letters.len() {
        if let Some(bit) = letter_bit(letters[offset])
            && taken_mask & bit == 0
        {
            return Some(offset);
        }

        if initials_only {
            while offset < letters.len() && letters[offset].is_alphabetic() {
                offset += 1;
            }

            offset += 1;
        } else {
            offset += 1;
        }
    }

    None
}

pub fn assigned_accelerators(rows: &[MenuRow]) -> Vec<Option<u32>> {
    let mut assigned: Vec<Option<u32>> = rows.iter().map(|row| row.accelerator).collect();
    let mut taken_mask = rows
        .iter()
        .zip(&assigned)
        .filter_map(|(row, offset)| row.label.chars().nth(usize::try_from((*offset)?).ok()?))
        .filter_map(letter_bit)
        .fold(0_u32, |mask, bit| mask | bit);

    for initials_only in [true, false] {
        let mut missing = 0;

        for (index, row) in rows.iter().enumerate() {
            if assigned[index].is_some() || !is_accelerated(row) {
                continue;
            }
            if initials_only && row.checked.is_some() {
                missing += 1;
                continue;
            }

            let Some(offset) = first_free_letter(&row.label, taken_mask, initials_only) else {
                missing += 1;
                continue;
            };
            let Some(bit) = row.label.chars().nth(offset).and_then(letter_bit) else {
                missing += 1;
                continue;
            };

            taken_mask |= bit;
            assigned[index] = u32::try_from(offset).ok();

            if taken_mask.count_ones() == LETTER_COUNT {
                return assigned;
            }
        }

        if missing == 0 {
            break;
        }
    }

    assigned
}
