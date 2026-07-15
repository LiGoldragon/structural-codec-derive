//! The derive's entries are the ones compared INTO the table: every derived
//! `structural_entry()` must EQUAL `core-schema`'s hand-authored entry for the same
//! type (drift is a test failure), and the derived table's signatures must equal the
//! Core field signatures under `CoreUniverse::validate_table`.

use core_schema::fixture::{
    COMMIT_SEQUENCE, DATABASE_MARKER, DOCUMENTATION, FIELD, FLOAT, FixtureFamily, INTEGER,
    STATE_DIGEST, SUMMARY, TEXT,
};
use structural_codec::table::AddressedStructuralTable;
use structural_codec_derive_fixtures::{
    CommitSequence, DatabaseMarker, DerivedTable, Documentation, Field, Float, Integer,
    StateDigest, Summary, Text,
};

fn authored_table() -> AddressedStructuralTable {
    FixtureFamily::build()
        .standard_table()
        .expect("seal core-schema's authored table")
}

/// Each derived entry equals the authored entry for its type, byte-for-byte in the
/// structural-form data. The derive reproduces the hand-authored form as data.
#[test]
fn derived_entries_equal_the_authored_entries() {
    let authored = authored_table();

    assert_eq!(
        Integer::structural_entry(),
        *authored.entry(INTEGER).expect("Integer authored"),
    );
    assert_eq!(
        Float::structural_entry(),
        *authored.entry(FLOAT).expect("Float authored"),
    );
    assert_eq!(
        Text::structural_entry(),
        *authored.entry(TEXT).expect("Text authored"),
    );
    assert_eq!(
        Summary::structural_entry(),
        *authored.entry(SUMMARY).expect("Summary authored"),
    );
    assert_eq!(
        Documentation::structural_entry(),
        *authored
            .entry(DOCUMENTATION)
            .expect("Documentation authored"),
    );
    assert_eq!(
        Field::structural_entry(),
        *authored.entry(FIELD).expect("Field authored"),
    );
    assert_eq!(
        CommitSequence::structural_entry(),
        *authored
            .entry(COMMIT_SEQUENCE)
            .expect("CommitSequence authored"),
    );
    assert_eq!(
        StateDigest::structural_entry(),
        *authored.entry(STATE_DIGEST).expect("StateDigest authored"),
    );
    assert_eq!(
        DatabaseMarker::structural_entry(),
        *authored
            .entry(DATABASE_MARKER)
            .expect("DatabaseMarker authored"),
    );
}

/// The DERIVED table (sealed from the derive's own entries) satisfies the Core
/// layout: every codec signature equals the Core field signature, and the `Field`
/// meta-type's two decode forms are provably disjoint.
#[test]
fn the_derived_table_agrees_with_the_core_layout() {
    let family = FixtureFamily::build();
    let derived = DerivedTable::of_fixture_family()
        .seal()
        .expect("seal derived table");

    family
        .universe()
        .validate_table(&derived)
        .expect("every derived signature equals the Core field signature");
    derived
        .validate_disjoint()
        .expect("the Field constructors are provably disjoint");
}
