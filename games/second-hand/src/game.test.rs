pub mod game;
use game::{Action::*, Phase, Shop};
use vonk_core as _;

#[test]
fn repaired_watch_needs_regulation_before_payment() {
    let mut shop = Shop::new();
    for action in [Enter, Enter, Inspect, Repair, Enter] {
        shop.act(action);
    }
    assert_eq!(shop.phase, Phase::Bench);
    assert!(shop.running());
    assert_eq!(shop.cash, 30);
    shop.act(Slower);
    shop.act(Enter);
    assert_eq!(shop.phase, Phase::Receipt);
    assert_eq!(shop.cash, 58);
    assert_eq!(shop.served, 1);
}

fn complete_week(rush_days: usize) -> Shop {
    let mut shop = Shop::new();
    shop.act(Enter);
    for (parts, rate) in [
        (&[0][..], 1),
        (&[1], -2),
        (&[2], 2),
        (&[3], -3),
        (&[1, 2], 2),
    ] {
        let rush = shop.day < rush_days;
        if rush {
            shop.act(Right);
        }
        shop.act(Enter);
        for &part in parts {
            for _ in shop.part..part {
                shop.act(Right);
            }
            shop.act(Inspect);
            assert_eq!(shop.diagnosis(), game::PARTS[part].finding);
            for _ in shop.tool..part {
                shop.act(Tool);
            }
            shop.act(Repair);
        }
        for _ in 0..i32::abs(rate) {
            shop.act(if rate > 0 { Slower } else { Faster });
        }
        if shop.phase == Phase::Bench {
            shop.act(Enter);
        }
        assert_eq!(shop.phase, Phase::Receipt);
        assert_eq!(shop.paid, if rush { 70 } else { 48 });
        shop.act(Enter);
    }
    shop
}

#[test]
fn two_rush_fees_cover_the_target_but_one_falls_short() {
    let short = complete_week(1);
    assert_eq!((short.phase, short.cash), (Phase::Lost, 142));
    let profitable = complete_week(2);
    assert_eq!((profitable.phase, profitable.cash), (Phase::Won, 164));
}

#[test]
fn all_rush_jobs_fit_and_pay_once_even_on_last_turn() {
    let mut shop = complete_week(5);
    assert_eq!(shop.phase, Phase::Won);
    assert_eq!((shop.cash, shop.served), (230, 5));
    shop.act(Enter);
    assert_eq!(
        (shop.phase, shop.day, shop.cash, shop.served),
        (Phase::Title, 0, 40, 0)
    );
}

#[test]
fn missed_deadline_then_return_closes_shop() {
    let mut shop = Shop::new();
    for a in [Enter, Left, Enter, Inspect, Inspect, Tool, Repair] {
        shop.act(a);
    }
    assert_eq!((shop.turns, shop.cash), (2, 40));
    for a in [Repair, Repair, Enter, Enter, Return, Enter] {
        shop.act(a);
    }
    assert_eq!((shop.phase, shop.cash, shop.served), (Phase::Lost, 0, 0));
}
