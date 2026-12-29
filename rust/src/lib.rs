use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Example {
    pub stuff: String,
}

impl Example {
    pub fn new(value: String) -> Self {
        Example { stuff: value }
    }
}

#[cfg(test)]
mod tests {
    use super::Example;

    #[test]
    fn example_round_trips_through_json() {
        let example = Example::new("hello".into());
        let json = serde_json::to_string(&example).unwrap();
        assert_eq!(serde_json::from_str::<Example>(&json).unwrap(), example);
    }
}
