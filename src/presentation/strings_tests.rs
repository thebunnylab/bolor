//! The numbers and the counts, as a visitor in Brazil reads them.

use super::*;

#[test]
fn a_decimal_takes_a_comma() {
    assert_eq!(times(1.236), "1,24×");
    assert_eq!(times(2.0), "2,00×");
    assert_eq!(share(0.384), "38%");
    assert_eq!(share(1.0), "100%");
}

#[test]
fn a_thousand_takes_a_point() {
    assert_eq!(mesh(1118, 3232), "1.118 nós · 3.232 tubos");
    assert_eq!(mesh(999, 1_000_000), "999 nós · 1.000.000 tubos");
}

#[test]
fn the_label_counts_in_the_singular_and_the_plural() {
    assert_eq!(contents(0, 0), "sem aveia · sem sal");
    assert_eq!(contents(1, 1), "1 floco · 1 grão de sal");
    assert_eq!(contents(20, 42), "20 flocos · 42 grãos de sal");
    assert_eq!(contents_short(20, 42), "20 flocos · 42 sal");
    assert_eq!(contents_short(1, 0), "1 floco · 0 sal");
}

#[test]
fn the_clock_keeps_two_places_for_the_seconds() {
    assert_eq!(clock(0), "crescendo há 0:00");
    assert_eq!(clock(7), "crescendo há 0:07");
    assert_eq!(clock(125), "crescendo há 2:05");
}

#[test]
fn every_tool_and_every_hunger_has_its_words() {
    for held in [Tool::Oat, Tool::Salt, Tool::Scraper] {
        let (name, purpose) = tool(held);
        assert!(!name.is_empty() && !purpose.is_empty() && !hint(held).is_empty());
    }
    for felt in [Hunger::Lean, Hunger::Fair, Hunger::Greedy] {
        assert!(!hunger(felt).is_empty() && !mood(felt).is_empty());
    }
}
