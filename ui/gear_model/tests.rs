use super::*;
#[test]
fn blender_exports_keep_the_controls_and_normals() {
    for (device, zones) in [
        (Device::Mouse, &[1, 2, 3, 4, 5, 9][..]),
        // L’arceau est passif et sert à faire pivoter le casque (zone 0).
        (Device::Headset, &[0, 6, 7, 8, 10][..]),
    ] {
        let mesh = Mesh::blender(device);
        for v in &mesh.vertices {
            assert!(zones.contains(&v.part));
            assert!((0.97..1.03).contains(&dot(v.n, v.n)));
            assert!((0.49..=1.0).contains(&v.ao));
        }
        for &face in &mesh.faces {
            let [a, b, c] = face.map(|i| mesh.vertices[i as usize].part);
            assert_eq!([a, b], [b, c], "{device:?}, triangle {face:?}");
        }
    }
}

#[test]
fn orbit_depth_and_cost() {
    for d in [Device::Mouse, Device::Headset] {
        let mut cache = Cache::new();
        for fast in [true, false] {
            let mut key = Key {
                device: d,
                camera: Camera::home(d),
                highlight: 0,
                level: 25,
                fast,
                stage: Stage::Detail,
            };
            let start = std::time::Instant::now();
            let count = if cfg!(debug_assertions) { 3 } else { 40 };
            let mut digest = 0u64;
            for i in 0..count {
                key.camera.yaw = i * 360 / count;
                key.camera.pitch = (i * 35) % 172 - 86;
                let image = cache.image(key);
                assert!(image.data().as_chunks::<4>().0.iter().all(|p| p[3] == 255));
                let current = image
                    .data()
                    .iter()
                    .step_by(101)
                    .fold(0u64, |sum, &v| sum.wrapping_mul(157).wrapping_add(v.into()));
                assert_ne!(digest, current);
                digest = current;
            }
            println!(
                "{d:?} aperçu rapide={fast}, {} triangles, {:.2} ms/image",
                cache.mesh.get().unwrap().faces.len(),
                start.elapsed().as_secs_f64() * 1000. / count as f64
            );
        }
    }
}
fn key(d: Device) -> Key {
    Key {
        device: d,
        camera: Camera::home(d),
        highlight: 0,
        level: 40,
        fast: false,
        stage: Stage::Detail,
    }
}
#[test]
fn visible_parts_and_centering() {
    for d in [Device::Mouse, Device::Headset] {
        let mesh = Mesh::blender(d);
        let mut k = key(d);
        let (img, parts) = render(&mesh, k);
        let mut counts = [0usize; 11];
        for id in parts {
            counts[id as usize] += 1;
        }
        let important: &[usize] = match d {
            Device::Mouse => &[1, 2, 3, 4, 5, 9],
            Device::Headset => &[6, 7, 8, 10],
        };
        for &id in important {
            assert!(counts[id] > 30, "{d:?}, zone {id}, {counts:?}");
        }
        assert_eq!(img.width(), HERO[2] as u32 * 2);
        let angles = if d == Device::Mouse {
            [(0, 89), (-75, 17), (178, 8), (120, 60), (0, -89), (0, 9)]
        } else {
            [(0, 0), (90, 6), (-58, 14), (152, 34), (0, 89), (0, -88)]
        };
        let output = std::env::var_os("PANORAMA_PREVIEWS").map(std::path::PathBuf::from);
        let mut sheet = output
            .as_ref()
            .map(|_| Pixmap::new(img.width() * 3, img.height() * 2).unwrap());
        for (i, (yaw, pitch)) in angles.into_iter().enumerate() {
            k.camera.yaw = yaw;
            k.camera.pitch = pitch;
            k.fast = sheet.is_none();
            let (img, parts) = render(&mesh, k);
            let w = img.width() as usize;
            for (j, id) in parts.iter().enumerate() {
                if *id != 0 {
                    assert!(
                        j > w && j + w < parts.len() && j % w > 0 && j % w + 1 < w,
                        "{d:?} hors champ à {yaw}, {pitch}"
                    );
                }
            }
            if let Some(p) = sheet.as_mut() {
                p.draw_pixmap(
                    (i % 3) as i32 * img.width() as i32,
                    (i / 3) as i32 * img.height() as i32,
                    img.as_ref(),
                    &Default::default(),
                    tiny_skia::Transform::identity(),
                    None,
                );
            }
        }
        if let (Some(p), Some(dir)) = (sheet, output) {
            std::fs::create_dir_all(&dir).unwrap();
            let path = dir.join(format!("angles-{d:?}.png"));
            let mut enc =
                png::Encoder::new(std::fs::File::create(path).unwrap(), p.width(), p.height());
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header()
                .unwrap()
                .write_image_data(p.data())
                .unwrap();
        }
    }
}

#[test]
fn gallery_reuses_both_renders_without_touching_orbit() {
    clear();
    let mut canvas = Canvas::new(1200, 760);
    let devices = [Device::Mouse, Device::Headset];
    let covers = || {
        CACHE.with_borrow(|slots| {
            slots
                .each_ref()
                .map(|s| s.as_ref().unwrap().cover.as_ref().unwrap().data().as_ptr())
        })
    };
    for d in devices {
        showcase(&mut canvas, d, [0, 0, 240, 236]);
        cached(d, |cache| {
            assert!(cache.mesh.get().is_none());
            let png = cache.cover.as_ref().unwrap();
            assert_eq!(png.width() * 236, png.height() * 240);
            assert_eq!(png.data()[3], 0);
            assert!(png.data().chunks_exact(4).any(|p| p[3] == 255));
        });
    }
    let before = covers();
    workshop(&mut canvas);
    for d in devices {
        cached(d, |cache| {
            let mut k = key(d);
            k.camera.yaw += 40;
            cache.image(k);
        });
        showcase(&mut canvas, d, [0, 0, 240, 236]);
        cached(d, |cache| {
            assert_eq!(
                cache.view.as_ref().unwrap().0.camera.yaw,
                Camera::home(d).yaw + 40
            )
        });
    }
    assert_eq!(before, covers());
    clear();
    CACHE.with_borrow(|slots| assert!(slots.iter().all(Option::is_none)));
}
