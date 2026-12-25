use super::{SnapshotOptions, check, crop_rgba};

#[test]
fn a_snapshot_is_compared_with_its_reference_and_recorded_on_request() {
    let dir = std::env::temp_dir().join(format!("guirs-test-{}", std::process::id()));
    let (reference, new, diff) = (
        dir.join("panel.png"),
        dir.join("panel.new.png"),
        dir.join("panel.diff.png"),
    );
    let white = [255; 2 * 2 * 4];
    let mut dotted = white;
    dotted[12..15].fill(0);
    let exact = SnapshotOptions::exact();

    // Without a reference it fails, and leaves what was drawn to look at.
    let problem = check(&reference, 2, 2, &white, false, &exact).unwrap_err();
    assert!(problem.contains("no reference image"), "{problem}");
    assert_eq!((reference.exists(), new.exists()), (false, true));

    check(&reference, 2, 2, &white, true, &exact).unwrap();
    assert_eq!((reference.exists(), new.exists()), (true, false));
    check(&reference, 2, 2, &white, false, &exact).unwrap();

    let problem = check(&reference, 2, 2, &dotted, false, &exact).unwrap_err();
    assert!(problem.contains("1 of 4 pixels"), "{problem}");
    assert!(problem.contains("25.00%"), "{problem}");
    assert!(problem.contains("max delta 255"), "{problem}");
    assert!(problem.contains("the first at (1, 1)"), "{problem}");
    assert_eq!((new.exists(), diff.exists()), (true, true));

    // Tolerances allow small differences to pass cleanly.
    let by_pixels = SnapshotOptions::exact().max_diff_pixels(1);
    check(&reference, 2, 2, &dotted, false, &by_pixels).unwrap();
    assert_eq!((new.exists(), diff.exists()), (false, false));

    let by_ratio = SnapshotOptions::exact().max_diff_ratio(0.25);
    check(&reference, 2, 2, &dotted, false, &by_ratio).unwrap();

    let mut slight = white;
    slight[0] = 253;
    let by_channel = SnapshotOptions::exact().channel_threshold(2);
    check(&reference, 2, 2, &slight, false, &by_channel).unwrap();

    let problem = check(&reference, 1, 2, &white[..8], false, &exact).unwrap_err();
    let sizes = "1 × 2 pixels and the reference 2 × 2";
    assert!(problem.contains(sizes), "{problem}");
    assert_eq!((new.exists(), diff.exists()), (true, false));

    // Recording a change makes it the reference and clears what the failure left.
    check(&reference, 2, 2, &dotted, true, &exact).unwrap();
    check(&reference, 2, 2, &dotted, false, &exact).unwrap();
    assert_eq!((reference.exists(), new.exists()), (true, false));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn crop_rgba_extracts_logical_region_at_scale() {
    let image = guirs::Snapshot {
        width: 4,
        height: 4,
        pixels: (0..16).map(|i| (i << 16) | 0x22).collect(),
    };
    let (w, h, rgba) = crop_rgba(&image, guirs::Rect::new(1.0, 1.0, 1.0, 1.0), 2.0);
    assert_eq!((w, h), (2, 2));
    assert_eq!(rgba.len(), 2 * 2 * 4);
    assert_eq!(rgba[0], 10); // row 2, col 2
    assert_eq!(rgba[3], 255);
}
