use groovemesh_plr::*;

fn t(name: &str) -> Triad {
    Triad::from_name(name).unwrap()
}

#[test]
fn parallel_fifths_and_octaves_are_found_wherever_the_root_wraps() {
    let rules = CounterpointRules {
        max_voice_distance: None,
        ..CounterpointRules::new()
    };
    for root in 0..12u8 {
        // Every triad moved up a whole step carries its fifth along.
        let from = Triad::new(root, Quality::Major).unwrap();
        let to = Triad::new((root + 2) % 12, Quality::Major).unwrap();
        let err = rules.check(from, to).unwrap_err().to_string();
        assert!(err.contains("fifths"), "{from} {to} {err}");
        let octaves = CounterpointRules {
            no_parallel_fifths: false,
            ..rules.clone()
        };
        let to = Triad::new((root + 1) % 12, Quality::Major).unwrap();
        let err = octaves.check(from, to).unwrap_err().to_string();
        assert!(err.contains("octaves"), "{from} {to} {err}");
    }
    // A held common tone is not parallel motion.
    assert!(rules.check(t("C"), t("G")).is_ok());
    for from in Triad::all() {
        for op in [PLR::P, PLR::L, PLR::R] {
            assert!(rules.check(from, apply(op, from)).is_ok());
        }
    }
}

#[test]
fn midi_numbers_are_read_as_pitch_classes() {
    assert_eq!(nearest_triad(&[60, 64, 67]).unwrap(), t("C"));
    assert_eq!(nearest_triad(&[255]).unwrap(), nearest_triad(&[3]).unwrap());
    assert!(t("C").contains(64));
    assert_eq!(Triad::new_unchecked(254, Quality::Major).to_string(), "D");
}

#[test]
fn flats_are_names_too() {
    assert_eq!(t("Bb"), t("A#"));
    assert_eq!(t("Ebm"), t("D#m"));
}

#[test]
fn legal_path_reaches_the_target_or_says_so() {
    let rules = CounterpointRules::new();
    for from in Triad::all() {
        for to in Triad::all() {
            let path = rules.legal_path(from, to, 100).expect("all connected");
            assert_eq!(path.last().map_or(from, |s| s.1), to);
            assert_eq!(path.len(), Lattice::build().distance(from, to));
        }
    }
    assert!(rules.legal_path(t("C"), t("F#"), 1).is_none());
}
