//! One numbering scheme for the CLI and the service. Quartz coordinates are in points.
use std::ffi::{CStr, c_char};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, PartialEq)]
pub(super) struct Display {
    pub id: u32,
    pub bounds: Bounds,
    name: String,
}

unsafe extern "C" {
    fn win_keys_displays(
        context: *mut std::ffi::c_void,
        visit: unsafe extern "C" fn(*mut std::ffi::c_void, u32, Bounds, *const c_char),
    );
}

unsafe extern "C" fn collect(
    out: *mut std::ffi::c_void,
    id: u32,
    bounds: Bounds,
    name: *const c_char,
) {
    // The bridge calls us synchronously with the original exclusive pointer.
    let name = unsafe { CStr::from_ptr(name) }
        .to_string_lossy()
        .replace(char::is_control, " ");
    unsafe { (*out.cast::<Vec<Display>>()).push(Display { id, bounds, name }) };
}

fn sort(displays: &mut [Display]) {
    displays.sort_by(|a, b| {
        a.bounds
            .x
            .total_cmp(&b.bounds.x)
            .then_with(|| a.bounds.y.total_cmp(&b.bounds.y))
            .then(a.id.cmp(&b.id))
    });
}

pub(super) fn snapshot() -> Vec<Display> {
    let mut displays = Vec::new();
    unsafe { win_keys_displays(std::ptr::from_mut(&mut displays).cast(), collect) };
    sort(&mut displays);
    displays
}

fn table(displays: &[Display]) -> String {
    use std::fmt::Write;
    let mut text = String::from("N\tDisplay ID\tX\tY\tName\n");
    for (index, d) in displays.iter().enumerate() {
        let n = if index < 9 {
            (index + 1).to_string()
        } else {
            "-".into()
        };
        writeln!(
            text,
            "{n}\t{}\t{}\t{}\t{}",
            d.id, d.bounds.x, d.bounds.y, d.name
        )
        .unwrap();
    }
    text
}

pub fn list() -> Result<(), &'static str> {
    let displays = snapshot();
    if displays.is_empty() {
        return Err("no active displays in this GUI session");
    }
    print!("{}", table(&displays));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn display(id: u32, x: f64, y: f64) -> Display {
        Display {
            id,
            bounds: Bounds {
                x,
                y,
                width: 100.,
                height: 100.,
            },
            name: "Test".into(),
        }
    }
    #[test]
    fn layout_changes_renumber_without_reusing_ids_as_digits() {
        let mut layout = vec![
            display(15, 0., 0.),
            display(9, -100., 0.),
            display(20, 0., -100.),
        ];
        sort(&mut layout);
        assert_eq!(layout.iter().map(|d| d.id).collect::<Vec<_>>(), [9, 20, 15]);
        layout[0].bounds.x = 100.;
        sort(&mut layout);
        assert_eq!(layout[0].id, 20);
        assert!(table(&layout[2..]).contains("1\t9\t100\t0\tTest"));
    }
    #[test]
    fn extra_displays_have_no_shortcut() {
        let layout: Vec<_> = (1..=10).map(|i| display(i, i as f64, 0.)).collect();
        assert!(table(&layout).ends_with("9\t9\t9\t0\tTest\n-\t10\t10\t0\tTest\n"));
    }
}
