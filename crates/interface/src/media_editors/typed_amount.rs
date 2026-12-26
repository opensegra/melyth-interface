#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TypedAmount {
    typed: String,
}

impl TypedAmount {
    pub fn press_key(&mut self, key: &str) -> bool {
        match key {
            "-" => match self.typed.strip_prefix('-') {
                Some(positive) => self.typed = positive.to_owned(),
                None => self.typed.insert(0, '-'),
            },
            "." if !self.typed.contains('.') => self.typed.push('.'),
            "backspace" => return self.typed.pop().is_some(),
            digit if digit.len() == 1 && digit.chars().all(|letter| letter.is_ascii_digit()) => {
                self.typed.push_str(digit);
            }
            _ => return false,
        }

        true
    }

    pub fn amount(&self) -> Option<f32> {
        if self.typed.is_empty() { None } else { Some(self.typed.parse().unwrap_or(0.0)) }
    }
}

#[cfg(test)]
mod tests {
    use super::TypedAmount;

    fn typed(keys: &[&str]) -> TypedAmount {
        let mut amount = TypedAmount::default();

        for key in keys {
            amount.press_key(key);
        }

        amount
    }

    #[test]
    fn digits_a_point_and_a_sign_make_an_amount() {
        assert_eq!(typed(&["1", "2", ".", "5", "-"]).amount(), Some(-12.5));
        assert_eq!(typed(&["-"]).amount(), Some(0.0));
    }

    #[test]
    fn erasing_every_key_leaves_the_pointer_in_charge() {
        assert_eq!(typed(&["4", "backspace"]).amount(), None);
        assert!(!typed(&[]).press_key("backspace"));
        assert!(!typed(&[]).press_key("q"));
    }
}
