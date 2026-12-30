//! Illustrations des périphériques centrées sur une rangée de 92 px.
use super::*;
use crate::peripherals::Vendor;

const BLACK: Ink = 0x090b0f;
const STEEL: Ink = 0x89909a;
const PEARL: Ink = 0xe7e9eb;
const LIGHT: Ink = 0xffc19b;

pub(super) fn artwork(c: &mut Canvas, vendor: Vendor, center: i32, y: i32) {
    match vendor {
        Vendor::Logitech => {
            mouse(c, center - 151, y);
            headset(c, center - 27, y);
        }
        Vendor::Io => keyboard(c, center - 89, y),
    }
}

fn mouse(c: &mut Canvas, x: i32, y: i32) {
    // Axes communs aux coques, aux deux palettes et au rouleau cranté.
    let at = |(u, v): (i32, i32)| {
        (
            x + 89 + ((67 * u - 74 * v) as f32 / 100.).round() as i32,
            y + 44 + ((74 * u + 67 * v) as f32 / 100.).round() as i32,
        )
    };
    let shell = [
        (-14, -40),
        (-7, -42),
        (7, -42),
        (15, -40),
        (19, -36),
        (21, -28),
        (21, -14),
        (20, 1),
        (23, 16),
        (23, 24),
        (21, 31),
        (17, 37),
        (10, 41),
        (4, 42),
        (-5, 42),
        (-12, 40),
        (-18, 36),
        (-22, 30),
        (-24, 22),
        (-23, 12),
        (-20, 2),
        (-20, -8),
        (-22, -24),
        (-20, -34),
    ]
    .map(at);
    c.polygon(&shell.map(|(u, v)| (u + 2, v + 4)), BLACK);
    c.polygon(&shell, 0x777e89);
    c.polygon(
        &[
            (-21, -21),
            (-12, -38),
            (13, -39),
            (20, -30),
            (19, 2),
            (22, 18),
            (21, 26),
            (17, 33),
            (10, 38),
            (0, 40),
            (-11, 38),
            (-19, 32),
            (-23, 23),
            (-22, 13),
            (-19, 3),
        ]
        .map(at),
        0xbfc4cc,
    );
    c.polygon(
        &[
            (-20, -19),
            (14, -25),
            (17, -6),
            (18, 8),
            (20, 21),
            (18, 28),
            (12, 34),
            (4, 37),
            (-4, 37),
            (-13, 34),
            (-19, 29),
            (-22, 21),
            (-21, 12),
            (-18, 1),
        ]
        .map(at),
        PEARL,
    );
    c.line(
        &[(-21, 15), (-20, 23), (-16, 29), (-10, 32), (-3, 33)].map(at),
        1.4,
        WHITE,
    );
    // Les boutons sont enchâssés dans la coque claire.
    c.polygon(
        &[
            (-21, -24),
            (-19, -34),
            (-14, -39),
            (-7, -41),
            (7, -41),
            (15, -39),
            (19, -34),
            (20, -27),
            (19, -4),
            (6, 2),
            (-5, 2),
            (-18, -4),
        ]
        .map(at),
        BLACK,
    );
    for side in [-1, 1] {
        let p = |(u, v)| at((u * side, v));
        c.polygon(
            &[
                (1, -40),
                (9, -40),
                (15, -38),
                (18, -34),
                (20, -25),
                (18, -6),
                (6, 0),
                (1, 0),
                (1, -12),
                (5, -16),
                (5, -31),
                (1, -34),
            ]
            .map(p),
            if side < 0 { 0x444951 } else { 0x2a2e36 },
        );
        c.line(
            &[(2, -40), (11, -39), (16, -37), (18, -33)].map(p),
            0.9,
            STEEL,
        );
        c.line(&[(18, -6), (6, 0), (2, 0)].map(p), 0.8, 0x646b75);
    }
    c.line(&[(0, -30), (0, -18)].map(at), 6., 0x11151c);
    c.line(&[(0, -29), (0, -19)].map(at), 4.5, 0x676f7c);
    for v in (-29..=-19).step_by(2) {
        c.line(&[(-2, v), (2, v)].map(at), 0.9, 0x24282e);
    }
    c.line(&[(-3, -29), (-3, -19)].map(at), 1.2, ACCENT);
    c.line(&[(-19, -7), (-19, 7)].map(at), 3.3, BLACK);
    c.line(&[(-19, -6), (-19, -1)].map(at), 1.4, STEEL);
    c.line(&[(-19, 2), (-19, 6)].map(at), 1.4, ACCENT);
    c.line(&[(0, 7), (0, 10)].map(at), 1.9, 0x727882);
}

fn headset(c: &mut Canvas, x: i32, y: i32) {
    let at = |(u, v)| (x + u, y + v);
    c.tint([x + 44, y + 81, 90, 7], 3, 0, 60);
    // Arceau suspendu et coussin intérieur.
    let arc = [
        (51, 42),
        (51, 33),
        (54, 24),
        (59, 17),
        (66, 12),
        (76, 9),
        (89, 8),
        (102, 9),
        (112, 12),
        (119, 17),
        (124, 24),
        (127, 33),
        (127, 42),
    ];
    c.line(&arc.map(at), 9., BLACK);
    c.line(&arc.map(at), 6.5, 0x505762);
    c.line(&arc.map(|(u, v)| at((u, v - 2))), 1.3, STEEL);
    c.line(
        &[(62, 18), (71, 14), (80, 12), (98, 12), (107, 14), (116, 18)].map(at),
        10.,
        0x101217,
    );
    c.line(
        &[(63, 16), (74, 12), (89, 11), (104, 12), (115, 16)].map(at),
        5.,
        0x333841,
    );
    c.line(
        &[(67, 14), (76, 11), (88, 10), (101, 11)].map(at),
        1.,
        0x69717d,
    );
    for side in [-1, 1] {
        let p = |(u, v)| at((89 + side * u, v));
        // Double glissière et bague de réglage en aluminium.
        for u in [33, 39] {
            c.line(&[p((u, 29)), p((u - 1, 50))], 4., BLACK);
            c.line(&[p((u, 30)), p((u - 1, 49))], 2.4, STEEL);
            c.line(&[p((u, 32)), p((u, 39))], 0.8, PEARL);
        }
        c.line(&[p((32, 29)), p((40, 29))], 6., 0x171a20);
        c.line(&[p((32, 29)), p((40, 29))], 1.2, ACCENT);
        let pad = [p((25, 51)), p((20, 70))];
        c.line(&pad, 25., BLACK);
        c.line(&pad, 21., 0x363b43);
        c.line(&pad, 17., 0x20232b);
        c.line(&pad, 11., 0x090b10);
        c.line(&[p((17, 49)), p((14, 56)), p((11, 68))], 1., 0x606771);
        let cup = [p((38, 50)), p((34, 71))];
        c.line(&cup, 23., BLACK);
        c.line(&cup, 20., 0x59606a);
        c.line(&cup, 18., 0x242831);
        c.line(&cup, 14., 0x12151c);
        c.line(&[p((42, 47)), p((37, 74))], 2., 0x454c57);
        c.line(&[p((44, 47)), p((42, 56))], 1.3, ACCENT);
        c.line(&[p((39, 50)), p((36, 65))], 0.9, 0x747c86);
        for v in [48, 52, 56] {
            c.line(&[p((32, v)), p((35, v + 1))], 0.8, STEEL);
        }
    }
    // Micro articulé, placé devant le coussin.
    for (r, ink) in [(6, BLACK), (5, STEEL), (4, 0x1e222b), (2, ACCENT)] {
        c.dot(x + 123, y + 66, r, ink);
    }
    let boom = [(122, 68), (114, 75), (103, 80), (90, 82), (82, 82)].map(at);
    c.line(&boom, 4., BLACK);
    c.line(&boom, 1.5, STEEL);
    c.panel([x + 72, y + 78, 16, 8], 4, BLACK, 0x5c636f);
    c.rect([x + 83, y + 80, 2, 4], 0, ACCENT);
}

fn keyboard(c: &mut Canvas, x: i32, y: i32) {
    c.tint([x + 6, y + 60, 166, 26], 5, 0, 85);
    // Clavier, pavé numérique amovible et repose-poignets séparés.
    for (u, w, top) in [(7, 132, 18), (140, 32, 8)] {
        c.panel([x + u, y + top, w, 67 - top], 3, BLACK, 0x565c66);
        c.rect([x + u + 2, y + top + 1, w - 4, 1], 0, STEEL);
        c.rect([x + u + 2, y + 64, w - 4, 1], 0, 0xc06340);
        c.panel([x + u, y + 67, w, 17], 3, 0x242831, BLACK);
        c.rect([x + u + 1, y + 68, w - 2, 2], 1, 0x41464e);
        c.rect([x + u + 2, y + 81, w - 4, 1], 0, 0x17191e);
    }
    // Molette et mini-afficheur avec une courbe d'activité.
    c.panel([x + 94, y + 6, 44, 14], 3, BLACK, 0x5f6570);
    c.rect([x + 98, y + 9, 21, 8], 1, 0x34251f);
    c.line(
        &[
            (99, 15),
            (103, 14),
            (106, 11),
            (109, 14),
            (113, 10),
            (117, 12),
        ]
        .map(|(u, v)| (x + u, y + v)),
        1.1,
        ACCENT,
    );
    c.dot(x + 129, y + 13, 5, 0x686f78);
    c.dot(x + 129, y + 13, 4, 0x1d212a);
    c.rect([x + 128, y + 9, 1, 3], 0, LIGHT);
    let mut key = |u, v, w, h, ink| {
        let (a, b) = (x + u, y + v);
        c.rect([a, b, w - 1, h], 0, 0x30353e);
        c.rect([a, b, w - 1, 1], 0, 0x515762);
        c.rect([a + 2, b + 2, if w > 8 { w - 5 } else { 2 }, 1], 0, ink);
    };
    key(10, 21, 7, 5, ACCENT);
    for i in 0..12 {
        key(
            21 + i * 7 + i / 4 * 2,
            21,
            7,
            5,
            if i % 4 == 0 { ACCENT } else { LIGHT },
        );
    }
    let rows: &[&[i32]] = &[
        &[7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 14],
        &[10, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 11],
        &[12, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 16],
        &[16, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 19],
        &[9, 9, 9, 42, 9, 9, 9, 9],
    ];
    for (row, widths) in rows.iter().enumerate() {
        let mut u = 10;
        for &w in *widths {
            let ink = if w > 7 || (row == 1 && u == 27) || (row == 2 && (22..=36).contains(&u)) {
                ACCENT
            } else {
                0xbac0ca
            };
            key(u, 28 + 7 * row as i32, w, 6, ink);
            u += w;
        }
    }
    for i in 0..3 {
        for v in [21, 28, 35, 56] {
            key(
                117 + i * 7,
                v,
                7,
                if v == 21 { 5 } else { 6 },
                if v == 56 { ACCENT } else { STEEL },
            );
        }
    }
    key(124, 49, 7, 6, ACCENT);
    for i in 0..4 {
        for v in [11, 18, 28, 35, 42, 49, 56] {
            if (i == 3 && (v == 42 || v == 56)) || (i == 1 && v == 56) {
                continue;
            }
            let w = if i == 0 && v == 56 { 14 } else { 7 };
            let h = if i == 3 && (v == 35 || v == 49) {
                13
            } else {
                6
            };
            key(
                143 + i * 7,
                v,
                w,
                h,
                if v < 28 || i == 3 { ACCENT } else { LIGHT },
            );
        }
    }
}
