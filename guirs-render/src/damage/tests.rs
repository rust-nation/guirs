//! Tests of how a frame's damage brings an older buffer up to it.

use crate::damage::{Change, plan};
use crate::draw::canvas::IRect;
use crate::region::Region;

#[test]
fn moves_missed_by_a_buffer_add_up_to_one() {
    let all = IRect::new(0, 0, 200, 400);
    let list = IRect::new(0, 40, 200, 360);
    let strip = |y, h| {
        let mut region = Region::EMPTY;
        region.add(IRect::new(0, y, 200, h));
        region
    };
    let history = [
        Some(Change {
            damage: strip(385, 15),
            moved: Some((list, (0, -15))),
        }),
        Some(Change {
            damage: strip(380, 20),
            moved: Some((list, (0, -20))),
        }),
        None,
        None,
    ];
    let plan = |damage, moved, age| plan(damage, moved, Some(age), false, all, &history).unwrap();

    // Three frames old: one move by 45 rows, and the 45 rows they brought into view.
    let (region, moved) = plan(strip(390, 10), Some((list, (0, -10))), 3);
    assert_eq!(moved, Some((list, (0, -45))));
    let bottom = IRect::new(0, 355, 200, 45);
    assert!(region.iter().all(|r| r.intersect(bottom) == *r));
    assert_eq!(region.area(), bottom.pixels() as i64);

    // A frame that moves nothing still moves an older buffer.
    let mut thumb = Region::EMPTY;
    thumb.add(IRect::new(190, 80, 8, 40));
    let (region, moved) = plan(thumb, None, 2);
    assert_eq!(moved, Some((list, (0, -15))));
    assert_eq!(region.area(), 200 * 15 + 8 * 40);

    // Moving back cancels out: nothing moves, and only the strip in view is redrawn.
    let (region, moved) = plan(strip(40, 15), Some((list, (0, 15))), 2);
    assert_eq!(moved, None);
    assert_eq!(
        region.iter().copied().collect::<Vec<_>>(),
        [IRect::new(0, 40, 200, 15)]
    );

    // Another rectangle moving redraws both instead.
    let inner = IRect::new(10, 100, 180, 120);
    let (region, moved) = plan(strip(390, 10), Some((inner, (0, -10))), 2);
    assert_eq!(moved, None);
    assert!(region.area() >= list.pixels() as i64);
}
