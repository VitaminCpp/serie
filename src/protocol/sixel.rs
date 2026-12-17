use std::fmt::Write;

use image::{imageops, RgbaImage};
use ratatui::crossterm::terminal;

// Windows Terminal uses a virtual VT340 raster, independent of the font and DPI.
// See SixelParser::CellSizeForLevel in microsoft/terminal.
const DEFAULT_CELL_SIZE: (u16, u16) = (10, 20);

pub(super) fn cell_size(windows_terminal: bool) -> (u16, u16) {
    // A WSL PTY can report physical pixels even though Windows Terminal
    // interprets Sixel coordinates on its fixed virtual grid.
    if windows_terminal {
        return DEFAULT_CELL_SIZE;
    }
    if let Ok(size) = terminal::window_size() {
        if size.columns > 0 && size.rows > 0 {
            let width = size.width / size.columns;
            let height = size.height / size.rows;
            if width > 0 && height > 0 {
                return (width, height);
            }
        }
    }
    DEFAULT_CELL_SIZE
}

pub(super) fn encode(
    image: &RgbaImage,
    columns: usize,
    cell_width: u16,
    cell_height: u16,
) -> String {
    let width = columns * usize::from(cell_width);
    let height = u32::from(cell_height);
    // Keep the original branch colors, including on the transparent edges.
    let scaled = imageops::resize(image, width as u32, height, imageops::FilterType::Nearest);

    // Erase the previous row before drawing transparent pixels (P2=1). Sixel
    // cursor movement varies by terminal, so restore and advance one buffer
    // cell to match the ForcedWidth used by the ratatui backend.
    let mut out = format!("\x1b7\x1b[{columns}X\x1bP0;1;0q\"1;1;{width};{height}");
    let mut palette = Vec::new();
    let mut planes: Vec<Vec<u8>> = Vec::new();
    for top in (0..height).step_by(6) {
        if top != 0 {
            out.push('-');
        }
        for y in top..height.min(top + 6) {
            for x in 0..width {
                let [r, g, b, alpha] = scaled.get_pixel(x as u32, y).0;
                // Sixel has binary transparency.
                if alpha < 128 {
                    continue;
                }
                let rgb = [r, g, b].map(|v| ((u16::from(v) * 100 + 127) / 255) as u8);
                let index = color_index(&mut palette, rgb, &mut out);
                if index == planes.len() {
                    planes.push(vec![0; width]);
                }
                planes[index][x] |= 1 << (y - top);
            }
        }
        // Each character describes six vertical pixels of a single color.
        // Return to the left margin between planes, omitting trailing blanks.
        let mut first = true;
        for (index, plane) in planes.iter_mut().enumerate() {
            if let Some(end) = plane.iter().rposition(|&bits| bits != 0) {
                if !first {
                    out.push('$');
                }
                first = false;
                write!(out, "#{index}").unwrap();
                for run in plane[..=end].chunk_by(|a, b| a == b) {
                    let ch = char::from(b'?' + run[0]);
                    if run.len() > 3 {
                        write!(out, "!{}{ch}", run.len()).unwrap();
                    } else {
                        out.extend(std::iter::repeat_n(ch, run.len()));
                    }
                }
                plane[..=end].fill(0);
            }
        }
    }
    out.push_str("\x1b\\\x1b8\x1b[C");
    out
}

fn color_index(palette: &mut Vec<[u8; 3]>, rgb: [u8; 3], out: &mut String) -> usize {
    if let Some(index) = palette.iter().position(|&color| color == rgb) {
        return index;
    }
    // Preserve all colors in normal graphs. Very large custom palettes may
    // exhaust the terminal's 256 registers, so reuse the nearest RGB entry.
    if palette.len() == 256 {
        return palette
            .iter()
            .enumerate()
            .min_by_key(|(_, color)| {
                color
                    .iter()
                    .zip(rgb)
                    .map(|(&a, b)| u32::from(a.abs_diff(b)).pow(2))
                    .sum::<u32>()
            })
            .unwrap()
            .0;
    }
    let index = palette.len();
    palette.push(rgb);
    let [r, g, b] = rgb;
    write!(out, "#{index};2;{r};{g};{b}").unwrap();
    index
}

#[cfg(test)]
mod tests {
    use image::Rgba;

    use super::*;

    #[test]
    fn encodes_planes_runs_and_partial_bands() {
        let mut image = RgbaImage::new(8, 8);
        for x in 0..4 {
            for y in 0..6 {
                image.put_pixel(x, y, Rgba([255, 0, 0, 255]));
            }
        }
        image.put_pixel(5, 0, Rgba([0, 128, 255, 128]));
        image.put_pixel(6, 0, Rgba([0, 255, 0, 127]));
        image.put_pixel(0, 7, Rgba([255, 0, 0, 255]));
        assert_eq!(
            encode(&image, 2, 4, 8),
            "\x1b7\x1b[2X\x1bP0;1;0q\"1;1;8;8#0;2;100;0;0#1;2;0;50;100#0!4~$#1!5?@-#0A\x1b\\\x1b8\x1b[C"
        );
    }

    #[test]
    fn windows_terminal_rows_fill_exactly_one_text_line() {
        for columns in [1, 2, 6] {
            let image = RgbaImage::from_pixel(columns * 25, 50, Rgba([0, 255, 0, 255]));
            let (w, h) = DEFAULT_CELL_SIZE;
            let width = columns * 10;
            assert_eq!(
                encode(&image, columns as usize, w, h),
                format!("\x1b7\x1b[{columns}X\x1bP0;1;0q\"1;1;{width};20#0;2;0;100;0#0!{width}~-#0!{width}~-#0!{width}~-#0!{width}B\x1b\\\x1b8\x1b[C")
            );
        }
    }

    #[test]
    fn excess_colors_reuse_the_nearest_register() {
        let mut palette = Vec::new();
        let mut out = String::new();
        for n in 0..256 {
            let rgb = [(n / 16) as u8, (n % 16) as u8, 0];
            assert_eq!(color_index(&mut palette, rgb, &mut out), n);
        }
        assert_eq!(color_index(&mut palette, [3, 5, 1], &mut out), 53);
        assert_eq!(palette.len(), 256);
    }
}
