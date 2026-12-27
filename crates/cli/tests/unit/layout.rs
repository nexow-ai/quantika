use super::*;

const SCREEN: Rect = Rect::new(0, 0, 160, 40);

fn pane(id: PaneId) -> Tree {
    Tree::Pane(id)
}

/// 1 on the left, 2 over 3 on its right.
fn three() -> Tree {
    let mut tree = pane(1);
    assert!(tree.split(SCREEN, 1, Side::Right, 2));
    assert!(tree.split(SCREEN, 2, Side::Down, 3));
    tree
}

fn area(tree: &Tree, id: PaneId) -> Rect {
    let areas = tree.areas(SCREEN);
    areas.iter().find(|(pane, _)| *pane == id).unwrap().1
}

#[test]
fn a_split_halves_the_pane_and_puts_the_new_one_on_its_side() {
    for (side, at, new) in [
        (Side::Left, (80, 0), (0, 0)),
        (Side::Right, (0, 0), (80, 0)),
        (Side::Up, (0, 20), (0, 0)),
        (Side::Down, (0, 0), (0, 20)),
    ] {
        let mut tree = pane(1);
        assert!(tree.split(SCREEN, 1, side, 2));
        let [old, added] = [1, 2].map(|id| area(&tree, id));
        assert_eq!(((old.x, old.y), (added.x, added.y)), (at, new), "{side:?}");
        assert_eq!(old.as_size(), added.as_size(), "{side:?}");
    }
}

#[test]
fn a_split_that_leaves_a_pane_too_small_changes_nothing() {
    for (screen, side, fits) in [
        (Rect::new(0, 0, 40, 6), Side::Right, true),
        (Rect::new(0, 0, 39, 6), Side::Right, false),
        (Rect::new(0, 0, 20, 12), Side::Down, true),
        (Rect::new(0, 0, 20, 11), Side::Down, false),
    ] {
        let mut tree = pane(1);
        assert_eq!(tree.split(screen, 1, side, 2), fits, "{screen:?} {side:?}");
        assert_eq!(tree == pane(1), !fits);
    }
    assert!(!pane(1).split(SCREEN, 9, Side::Right, 2), "no pane 9");
}

#[test]
fn closing_gives_the_room_and_the_focus_to_the_neighbour() {
    let mut tree = three();
    assert_eq!(tree.close(2), Some(3));
    assert_eq!(area(&tree, 3), Rect::new(80, 0, 80, 40));
    let mut tree = three();
    assert_eq!(tree.close(1), Some(2));
    assert_eq!(area(&tree, 2), Rect::new(0, 0, 160, 20));
    assert_eq!(tree.close(9), None);
    assert_eq!(tree.close(2), Some(3));
    assert_eq!(tree.close(3), None, "the last pane stays");
    assert_eq!(tree, pane(3));
}

#[test]
fn the_pane_beside_is_the_one_across_from_the_middle() {
    let mut tree = three();
    assert!(tree.split(SCREEN, 1, Side::Down, 4));
    // 1 over 4 on the left, 2 over 3 on the right.
    let beside = |from, side| tree.beside(SCREEN, from, side);
    assert_eq!(beside(1, Side::Right), Some(2));
    assert_eq!(beside(4, Side::Right), Some(3));
    assert_eq!(beside(3, Side::Left), Some(4));
    assert_eq!(beside(3, Side::Up), Some(2));
    assert_eq!(beside(1, Side::Down), Some(4));
    for (from, side) in [
        (1, Side::Left),
        (1, Side::Up),
        (3, Side::Right),
        (3, Side::Down),
    ] {
        assert_eq!(beside(from, side), None, "the screen's edge");
    }
}

#[test]
fn an_arrow_moves_the_border_on_its_side_or_else_the_one_opposite() {
    let mut tree = three();
    assert!(tree.resize(SCREEN, 1, Side::Right, 4));
    assert_eq!(area(&tree, 1).width, 84, "its right border goes right");
    assert!(tree.resize(SCREEN, 2, Side::Right, 4));
    assert_eq!(
        area(&tree, 1).width,
        88,
        "2's only border across is its left"
    );
    assert!(tree.resize(SCREEN, 3, Side::Up, 4));
    assert_eq!(area(&tree, 3).height, 24);
    assert!(
        !tree.resize(SCREEN, 1, Side::Down, 4),
        "1 is as tall as the screen"
    );
    assert!(!pane(1).resize(SCREEN, 1, Side::Left, 4));
    // It stops where a pane would get too small, and comes back at once.
    for _ in 0..100 {
        tree.resize(SCREEN, 1, Side::Right, 4);
    }
    assert_eq!(area(&tree, 2).width, LEAST.0);
    tree.resize(SCREEN, 1, Side::Left, 4);
    assert_eq!(area(&tree, 2).width, LEAST.0 + 4);
}

#[test]
fn a_border_drags_from_the_gap_beside_it_or_the_header_under_it() {
    let mut tree = three();
    for column in [79, 80] {
        assert_eq!(tree.border_at(SCREEN, column, 3), Some(vec![]));
    }
    assert_eq!(tree.border_at(SCREEN, 100, 20), Some(vec![true]));
    for row in [10, 19] {
        let over = "what the pane over it shows";
        assert_eq!(tree.border_at(SCREEN, 100, row), None, "{over}");
    }
    assert_eq!(
        tree.border_at(SCREEN, 40, 20),
        None,
        "1 has no border there"
    );
    assert!(tree.is_across(&[]) && !tree.is_across(&[true]));
    assert_eq!(tree.edge(SCREEN, &[true]), Some(20));
    tree.drag(SCREEN, &[true], 30);
    assert_eq!(area(&tree, 3), Rect::new(80, 30, 80, 10));
    tree.drag(SCREEN, &[true], 39);
    assert_eq!(area(&tree, 3).height, LEAST.1);
}

#[test]
fn evening_out_gives_a_row_of_three_a_third_each() {
    let mut tree = pane(1);
    assert!(tree.split(SCREEN, 1, Side::Right, 2));
    assert!(tree.split(SCREEN, 2, Side::Right, 3));
    assert_eq!([1, 2, 3].map(|id| area(&tree, id).width), [80, 40, 40]);
    tree.even();
    assert_eq!([1, 2, 3].map(|id| area(&tree, id).width), [53, 54, 53]);
}

#[test]
fn a_pane_that_cant_be_restored_leaves_its_room_to_its_neighbour() {
    let tree = three();
    let saved = tree.save(&mut |id| json!({"pane": id}));
    let restored = Tree::restore(&saved, &mut |pane| {
        pane["pane"].as_u64().filter(|id| *id != 2)
    });
    assert_eq!(restored, Some(Tree::split_of(true, 0.5, pane(1), pane(3))));
    assert_eq!(Tree::restore(&saved, &mut |_| None), None);
    // A file edited by hand can say anything.
    for bad in [
        json!(null),
        json!({"split": "across"}),
        json!({"split": 3}),
        json!([]),
    ] {
        assert_eq!(Tree::restore(&bad, &mut |pane| pane["pane"].as_u64()), None);
    }
}

/// Numbers that look random and are the same on every run: xorshift64.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Whatever is done to a layout, on any screen: its panes cover the screen with no gap and no
/// overlap, none is smaller than it must be, and it's the same once saved and restored.
#[test]
fn ten_thousand_random_changes_keep_the_screen_covered() {
    const SCREENS: [(u16, u16); 9] = [
        (0, 0),
        (1, 1),
        (3, 2),
        (20, 6),
        (41, 13),
        (80, 24),
        (160, 40),
        (317, 83),
        (1000, 300),
    ];
    let mut dice = Dice(0x5eed);
    let (mut tree, mut focus, mut next) = (pane(0), 0, 1);
    let mut most = 0;
    for step in 0..10_000 {
        let (width, height) = SCREENS[dice.below(SCREENS.len())];
        let screen = Rect::new(dice.below(5) as u16, dice.below(5) as u16, width, height);
        let side = Side::ALL[dice.below(4)];
        let at = (dice.below(320) as u16, dice.below(90) as u16);
        match dice.below(10) {
            0..=2 => {
                if tree.split(screen, focus, side, next) {
                    focus = next;
                    next += 1;
                }
            }
            3 => focus = tree.close(focus).unwrap_or(focus),
            4 => drop(tree.resize(screen, focus, side, dice.below(30) as u16)),
            5 => {
                if let Some(border) = tree.border_at(screen, at.0, at.1) {
                    let edge = tree.edge(screen, &border).unwrap();
                    let on = if tree.is_across(&border) { at.0 } else { at.1 };
                    assert!(on == edge || on + 1 == edge, "step {step}");
                    tree.drag(screen, &border, dice.below(400) as u16);
                }
            }
            6 => focus = tree.beside(screen, focus, side).unwrap_or(focus),
            7 => {
                let panes = tree.panes();
                let other = panes[dice.below(panes.len())];
                let before = tree.areas(screen);
                tree.swap(focus, other);
                let place = |areas: &[(u64, Rect)], id| areas.iter().find(|a| a.0 == id).unwrap().1;
                let after = tree.areas(screen);
                assert_eq!(
                    place(&after, focus),
                    place(&before, other),
                    "step {step}: swapped"
                );
                assert_eq!(
                    place(&after, other),
                    place(&before, focus),
                    "step {step}: swapped"
                );
            }
            8 => {
                let before = tree.clone();
                if tree.turn(screen, focus) {
                    assert_ne!(tree, before, "step {step}: turned");
                    assert_eq!(tree.panes(), before.panes(), "step {step}: same order");
                } else {
                    assert_eq!(tree, before, "step {step}: left as it was");
                }
            }
            _ if dice.below(20) == 0 => tree.even(),
            _ => {}
        }

        let panes = tree.panes();
        most = most.max(panes.len());
        assert!(
            panes.contains(&focus),
            "step {step}: the focus is on a pane"
        );
        let areas = tree.areas(screen);
        assert_eq!(areas.iter().map(|(id, _)| *id).collect::<Vec<_>>(), panes);
        let covered: u32 = areas.iter().map(|(_, rect)| rect.area()).sum();
        assert_eq!(covered, screen.area(), "step {step}: no gap");
        for (index, (_, rect)) in areas.iter().enumerate() {
            assert_eq!(rect.intersection(screen), *rect, "step {step}: inside");
            for (_, other) in &areas[index + 1..] {
                assert!(!rect.intersects(*other), "step {step}: {rect} on {other}");
            }
        }
        if screen.width >= tree.least(true) && screen.height >= tree.least(false) {
            for (_, rect) in &areas {
                let fits = rect.width >= LEAST.0 && rect.height >= LEAST.1;
                assert!(fits, "step {step}: {rect} on {screen}");
            }
        }
        let saved = tree.save(&mut |id| json!({"pane": id})).to_string();
        let saved = serde_json::from_str(&saved).unwrap();
        let again = Tree::restore(&saved, &mut |pane| pane["pane"].as_u64());
        assert_eq!(again.as_ref(), Some(&tree), "step {step}: restored");
    }
    assert!(
        most > 10,
        "only {most} panes at most: the test tests little"
    );
}
