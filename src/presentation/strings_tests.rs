//! The words and the numbers, as a reader of each language meets them.

use super::*;

const PORTUGUESE: Language = Language::Portuguese;
const ENGLISH: Language = Language::English;

#[test]
fn a_decimal_takes_the_mark_of_its_language() {
    assert_eq!(of(PORTUGUESE).times(1.236), "1,24×");
    assert_eq!(of(ENGLISH).times(1.236), "1.24×");
    assert_eq!(of(PORTUGUESE).share(0.384), "38%");
    assert_eq!(of(ENGLISH).share(1.0), "100%");
}

#[test]
fn a_thousand_takes_the_mark_of_its_language() {
    assert_eq!(of(PORTUGUESE).mesh(1118, 3232), "1.118 nós · 3.232 tubos");
    assert_eq!(of(ENGLISH).mesh(1118, 3232), "1,118 nodes · 3,232 tubes");
    assert_eq!(
        of(PORTUGUESE).mesh(999, 1_000_000),
        "999 nós · 1.000.000 tubos"
    );
}

#[test]
fn the_label_counts_in_the_singular_and_the_plural() {
    assert_eq!(of(PORTUGUESE).contents(0, 0), "sem aveia · sem sal");
    assert_eq!(of(PORTUGUESE).contents(1, 1), "1 floco · 1 grão de sal");
    assert_eq!(
        of(PORTUGUESE).contents(20, 42),
        "20 flocos · 42 grãos de sal"
    );
    assert_eq!(
        of(ENGLISH).contents(20, 42),
        "20 flakes · 42 grains of salt"
    );
    assert_eq!(of(PORTUGUESE).contents_short(20, 42), "20 flocos · 42 sal");
    assert_eq!(of(ENGLISH).contents_short(1, 0), "1 flake · 0 salt");
}

#[test]
fn the_clock_keeps_two_places_for_the_seconds() {
    assert_eq!(of(PORTUGUESE).clock(0), "crescendo há 0:00");
    assert_eq!(of(PORTUGUESE).clock(125), "crescendo há 2:05");
    assert_eq!(of(ENGLISH).clock(7), "growing for 0:07");
}

#[test]
fn every_word_is_said_in_both_languages() {
    for table in WORDS.tables() {
        for (index, entry) in table.entries.iter().enumerate() {
            assert!(
                !entry.is_empty(),
                "the {} table has no word at {index}",
                table.tag
            );
        }
    }
    assert_eq!(
        of(PORTUGUESE).get(Word::Claim),
        "O melhor planejador de rotas não tem cérebro."
    );
    assert_eq!(
        of(ENGLISH).get(Word::Claim),
        "The best route planner has no brain."
    );
}

#[test]
fn a_reader_gets_the_language_they_asked_for() {
    assert_eq!(Language::of(&Locale::parse("pt-BR,en")), PORTUGUESE);
    assert_eq!(Language::of(&Locale::parse("en-US,pt")), ENGLISH);
    assert_eq!(Language::of(&Locale::parse("ja,en")), ENGLISH);
    assert_eq!(
        Language::of(&Locale::parse("ja")),
        PORTUGUESE,
        "the page's own language, when it has none of theirs"
    );
    assert_eq!(PORTUGUESE.other(), ENGLISH);
    assert_eq!(ENGLISH.other().code(), "PT");
}
