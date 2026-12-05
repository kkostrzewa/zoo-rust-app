//! Feeds the zoo animals: a tiny demo app for the zoo-standards post.

/// Daily food, in kilograms, for an animal of the given weight.
///
/// Zookeepers use a flat 3% of body weight; good enough for a demo.
#[must_use]
pub fn daily_food_kg(weight_kg: f64) -> f64 {
    weight_kg * 0.03
}

fn main() {
    for (animal, weight) in [("otter", 11.0), ("red panda", 5.5), ("zebra", 380.0)] {
        println!("{animal}: {:.2} kg/day", daily_food_kg(weight));
    }
}

#[cfg(test)]
mod tests {
    use super::daily_food_kg;

    #[test]
    fn zebra_eats_more_than_otter() {
        assert!(daily_food_kg(380.0) > daily_food_kg(11.0));
    }
}
