use serde_json::Value;

use super::*;
use crate::mask::{Component, Mask, Shape};
use crate::retouch::{Method, Patch};
use crate::testing::exposed;
use crate::{Adjustment, Look, WhiteBalance};

fn paths(a: &Edit, b: &Edit) -> Vec<String> {
    moved(a, b).iter().map(Setting::path).collect()
}

/// An edit with a mask, a repair patch, a crop, a custom white balance
/// and the fields left out at their defaults set: every kind of thing a
/// path goes through.
fn populated() -> Edit {
    let mut e = exposed(0.5);
    e.white_balance = WhiteBalance::Custom {
        temperature: 5200.0,
        tint: 0.002,
    };
    e.geometry.crop = Some(crate::geometry::Crop {
        x: 0.1,
        y: 0.1,
        w: 0.5,
        h: 0.5,
    });
    e.highlight_fill = Some("hl-1".into());
    e.lift = Some(1.0);
    let mut look = Look::default();
    look.light.exposure = -1.0;
    e.adjustments.push(Adjustment {
        id: 7,
        name: "Linear 1".into(),
        mask: Mask {
            components: vec![Component {
                shape: Shape::Linear {
                    from: [0.0, 0.0],
                    to: [1.0, 1.0],
                },
                ..Default::default()
            }],
            ..Default::default()
        },
        look,
        opacity: 0.8,
        ..Default::default()
    });
    e.retouch.patches.push(Patch {
        id: 3,
        method: Method::Heal,
        points: vec![[0.5, 0.5]],
        radius: 0.02,
        feather: 0.5,
        opacity: 1.0,
        ..Default::default()
    });
    e
}

#[test]
fn one_slider_is_one_setting_and_two_are_two() {
    let a = exposed(0.0);
    let mut b = exposed(0.5);
    assert_eq!(paths(&a, &b), ["light/exposure"]);
    b.light.tone.contrast = 0.2;
    assert_eq!(paths(&a, &b), ["light/exposure", "light/tone/contrast"]);
    assert!(paths(&a, &a).is_empty());
}

#[test]
fn the_process_and_the_placing_are_no_settings() {
    let a = exposed(0.5);
    let mut b = a.clone();
    b.process += 1;
    b.version += 1;
    b.placed_under = 1;
    assert!(moved(&a, &b).is_empty());
}

#[test]
fn a_mask_is_looked_into_by_its_id_and_one_added_is_structural() {
    let a = populated();
    let mut b = a.clone();
    b.adjustments[0].look.light.exposure = -0.5;
    assert_eq!(paths(&a, &b), ["adjustments/#7/look/light/exposure"]);
    assert!(!moved(&a, &b)[0].structural());

    let mut c = a.clone();
    c.adjustments.push(Adjustment {
        id: 8,
        ..Default::default()
    });
    let m = moved(&a, &c);
    assert_eq!(m.len(), 1);
    assert_eq!(m[0].path(), "adjustments");
    assert!(m[0].structural());

    let mut d = a.clone();
    d.retouch.patches[0].radius = 0.05;
    assert_eq!(paths(&a, &d), ["retouch/patches/#3/radius"]);
    d.retouch.patches.clear();
    assert!(moved(&a, &d)[0].structural());
}

#[test]
fn a_field_left_out_at_its_default_makes_its_object_one_setting() {
    let a = populated();
    let mut b = a.clone();
    // The opacity is left out at whole: the mask's keys differ.
    b.adjustments[0].opacity = 1.0;
    assert_eq!(paths(&a, &b), ["adjustments/#7"]);
    b.adjustments[0].look.light.exposure = 0.3;
    assert_eq!(paths(&a, &b), ["adjustments/#7"]);
    let held = outermost(moved(&a, &b).into_iter().chain(moved(&a, &{
        let mut c = a.clone();
        c.adjustments[0].look.light.exposure = 0.3;
        c
    })));
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].path(), "adjustments/#7");
}

#[test]
fn the_geometry_and_a_white_balances_mode_are_one_setting_each() {
    let a = populated();
    let mut b = a.clone();
    b.geometry.angle = 2.0;
    if let Some(crop) = &mut b.geometry.crop {
        crop.w = 0.4;
    }
    assert_eq!(paths(&a, &b), ["geometry"]);

    let mut c = a.clone();
    c.white_balance = WhiteBalance::Custom {
        temperature: 5200.0,
        tint: 0.004,
    };
    let tint = paths(&a, &c);
    assert_eq!(tint.len(), 1);
    assert!(tint[0].starts_with("white_balance/"), "{tint:?}");
    c.white_balance = WhiteBalance::AsShot;
    assert_eq!(paths(&a, &c), ["white_balance"]);
}

#[test]
fn put_back_takes_the_settings_from_the_base_and_the_rest_from_the_edit() {
    let a = populated();
    let mut b = a.clone();
    b.light.exposure = 1.5;
    b.vignette.amount = -0.5;
    b.adjustments[0].look.light.exposure = 0.25;
    b.process = a.process + 1;
    let exposure: Vec<Setting> = moved(&a, &b)
        .into_iter()
        .filter(|s| s.path() == "light/exposure")
        .collect();
    let put = put_back(&b, &exposure, &a).unwrap();
    assert_eq!(put.light.exposure, a.light.exposure);
    assert_eq!(put.vignette.amount, -0.5);
    assert_eq!(put.adjustments[0].look.light.exposure, 0.25);
    assert_eq!(put.process, b.process, "the edit's, not the base's");
    let all = put_back(&b, &moved(&a, &b), &a).unwrap();
    assert!(moved(&all, &a).is_empty());
}

/// Every leaf of a populated edit moved in turn: each move is a setting
/// [`moved`] finds, and [`put_back`] of what it found makes either edit
/// of the other, exactly. So no field is outside every setting, and no
/// path reads or writes the wrong place.
#[test]
fn every_leaf_moved_is_found_and_put_back_exactly() {
    let base = populated();
    let tree = crate::sparse::full_value(&base);
    let mut leaves = Vec::new();
    collect_leaves(&tree, String::new(), &mut leaves);
    let mut checked = 0;
    for pointer in leaves {
        if ["/version", "/process"].contains(&pointer.as_str()) {
            continue;
        }
        let mut changed = tree.clone();
        let leaf = changed.pointer_mut(&pointer).unwrap();
        *leaf = match leaf {
            Value::Bool(b) => Value::Bool(!*b),
            Value::Number(n) if n.is_u64() => Value::from(n.as_u64().unwrap() + 1),
            Value::Number(n) if n.is_i64() => Value::from(n.as_i64().unwrap() + 1),
            Value::Number(n) => Value::from(n.as_f64().unwrap() + 0.25),
            _ => continue,
        };
        let Ok(other) = serde_json::from_value::<Edit>(changed) else {
            continue;
        };
        if other == base {
            continue;
        }
        let found = moved(&base, &other);
        assert!(!found.is_empty(), "{pointer}: nothing found");
        assert_eq!(
            put_back(&other, &found, &base).as_ref(),
            Some(&base),
            "{pointer}: put back onto the moved edit"
        );
        assert_eq!(
            put_back(&base, &found, &other).as_ref(),
            Some(&other),
            "{pointer}: put back onto the base"
        );
        checked += 1;
    }
    assert!(checked > 100, "only {checked} leaves checked");
}

fn collect_leaves(v: &Value, pointer: String, out: &mut Vec<String>) {
    match v {
        Value::Object(o) => {
            for (k, v) in o {
                collect_leaves(v, format!("{pointer}/{k}"), out);
            }
        }
        Value::Array(a) => {
            for (i, v) in a.iter().enumerate() {
                collect_leaves(v, format!("{pointer}/{i}"), out);
            }
        }
        _ => out.push(pointer),
    }
}
