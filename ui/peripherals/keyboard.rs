//! Vue du clavier seule, sans lancer le logiciel du constructeur.
use super::*;
pub(super) fn draw(c: &mut Canvas, [x, y, w, h]: Box2) {
    let pt = |i: i32, j: i32| (x + (i * w + 255) / 510, y + (j * h + 102) / 205);
    let b = |i, j, a, b| {
        let (u, v) = pt(i, j);
        let (u2, v2) = pt(i + a, j + b);
        [u, v, (u2 - u).max(1), (v2 - v).max(1)]
    };
    let detail = w >= 400;
    let key = |c: &mut Canvas, i: i32, j: i32, width: i32, height: i32, name: &str| {
        let color = [
            0xff8a55, 0xec6b63, 0xe275a8, 0xb987f3, 0x9392ff, 0x6da9fd, 0x36c8ee, 0x49dfd5,
        ][(i / 64).clamp(0, 7) as usize];
        c.rect(b(i, j, width - 1, height - 1), 2, 0x070709);
        c.rect(b(i + 1, j + 1, width - 3, height - 3), 2, 0x454549);
        c.rect(
            b(i + 2, j + 2, width - 5, height - 5),
            2,
            if (i + j) % 3 == 0 { 0x2a2a2d } else { 0x242427 },
        );
        c.tint(b(i + 2, j + height - 2, width - 5, 1), 0, color, 125);
        if detail && !name.is_empty() {
            c.mid(b(i, j, width - 1, height - 2), name, -8, color);
        }
    };
    for (ox, oy, a) in [(1, 25, 412), (415, 4, 94)] {
        c.panel(b(ox, oy, a, 200 - oy), 5, 0x101012, 0x4d4d52);
        c.rect(b(ox + 2, 166, a - 4, 2), 1, 0x60636b);
        c.rect(b(ox + 1, 169, a - 2, 30), 3, 0x28282a);
        c.rect(b(ox + 2, 171, a - 4, 1), 0, 0x393935);
        c.rect(b(ox + 3, 196, a - 6, 2), 1, 0x171719);
    }
    c.panel(b(293, 2, 118, 28), 4, 0x19191b, 0x49494c);
    c.rect(b(302, 6, 55, 18), 2, 0x060609);
    if detail {
        c.mid(b(302, 6, 55, 18), "be quiet!", -9, WHITE);
    }
    let (a, t) = pt(392, 16);
    c.dot(a, t, if detail { 12 } else { 5 }, 0x646469);
    c.dot(a, t, if detail { 10 } else { 4 }, 0x232326);
    c.rect(b(391, 7, 2, 6), 0, 0xf7964e);
    for j in 0..3 {
        c.rect(b(363 + j * 7, 10, 5, 11), 1, 0x49494b);
    }
    key(c, 7, 31, 21, 19, "Esc");
    for i in 0..12 {
        key(
            c,
            48 + i * 23 + i / 4 * 9,
            31,
            22,
            19,
            &format!("F{}", i + 1),
        );
    }
    let rows: &[(&str, &[i32])] = &[
        (
            "²1234567890°+←",
            &[22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 44],
        ),
        (
            "⇥AZERTYUIOP^$↵",
            &[33, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 33],
        ),
        (
            "⇪QSDFGHJKLM%µ",
            &[40, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22],
        ),
        (
            "⇧<WXCVBN,;:!⇧",
            &[29, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 59],
        ),
        ("⌃◇⎇ ⎇◇☰⌃", &[29, 29, 29, 127, 29, 29, 29, 29]),
    ];
    for (j, (labels, widths)) in rows.iter().enumerate() {
        let mut a = 7;
        for (i, (ch, k)) in labels.chars().zip(*widths).enumerate() {
            let name = if j == 4 && [0, 7].contains(&i) {
                "Ctrl".to_string()
            } else {
                ch.to_string()
            };
            key(
                c,
                a,
                54 + j as i32 * 22,
                *k,
                if ch == '↵' { 44 } else { 22 },
                &name,
            );
            a += k;
        }
    }
    for i in 0..3 {
        for j in [0, 1, 2, 5] {
            key(
                c,
                343 + 22 * i,
                32 + j * 22,
                22,
                if j == 0 { 18 } else { 22 },
                [
                    ["P", "A", "B"],
                    ["I", "↖", "⇞"],
                    ["S", "↘", "⇟"],
                    ["←", "↓", "→"],
                ][j.min(3) as usize][i as usize],
            );
        }
    }
    key(c, 365, 120, 22, 22, "↑");
    for (j, labels) in ["◆◆◆◆", "NC÷×", "789−", "456+", "123 ", "0 .↵"]
        .into_iter()
        .enumerate()
    {
        for (i, label) in labels.chars().enumerate() {
            if label == ' ' {
                continue;
            }
            key(
                c,
                418 + i as i32 * 22,
                32 + j as i32 * 22,
                if label == '0' { 44 } else { 22 },
                if label == '+' { 44 } else { 22 },
                &label.to_string(),
            )
        }
    }
    for i in 0..4 {
        c.rect(b(419 + i * 22, 8, 19, 19), 3, 0x252529);
        c.rect(b(422 + i * 22, 11, 13, 13), 2, 0x0c1016);
        c.rect(
            b(426 + i * 22, 15, 5, 5),
            1,
            [0x39beb3, 0x9071d5, 0xb26060, 0xe39a66][i as usize],
        );
    }
}
