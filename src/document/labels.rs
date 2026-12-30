//! Use the same PDF drawing operations for the preview and the saved file.
use super::*;

const SIZE: f32 = 10.0;

// Only extend a label into a visibly clear strip. Looking at the redacted page
// also catches rules, pictures and scan content with no text coordinates.
fn room(area: Rect, desired: f32, areas: &[(Rect, String)], pix: &Pixmap, scale: f32) -> f32 {
    if area.width() >= desired {
        return area.width();
    }
    let mut right = (area.left() + desired + 2.).min((pix.x() as f32 + pix.width() as f32) / scale);
    for (other, _) in areas {
        if other.left() >= area.left()
            && *other != area
            && other.top() < area.bottom()
            && other.bottom() > area.top()
        {
            right = right.min(other.left());
        }
    }
    let top = ((area.top() * scale).floor() as i32 - pix.y()).clamp(0, pix.height() as i32);
    let bottom = ((area.bottom() * scale).ceil() as i32 - pix.y()).clamp(0, pix.height() as i32);
    let start = ((area.right() * scale).ceil() as i32 - pix.x()).max(0);
    let end = ((right * scale).floor() as i32 - pix.x()).min(pix.width() as i32);
    let data = pix.samples();
    for x in start..end {
        if (top..bottom).any(|y| data[y as usize * pix.stride() as usize + x as usize] < 235) {
            right = (x + pix.x()) as f32 / scale;
            break;
        }
    }
    (right - area.left() - 2.).max(area.width())
}

pub(super) fn draw(
    doc: &mut PdfDocument,
    page: &mut PdfPage,
    areas: &[(Rect, String)],
) -> Result<()> {
    let (font, _, _) = page.insert_font(doc, &InsertFontOptions::new("Helvetica"))?;
    let metrics = mupdf::Font::new("Helvetica")?;
    let inv = page
        .ctm()?
        .invert()
        .context(tr("Ongeldige paginarotatie", "Invalid page rotation"))?;
    let scale = scale_for(page, 2.)?;
    let mut raster = None;
    let mut cmds = String::from("q 0 g\n");
    for (r, label) in areas {
        let mut em = 0.;
        for c in label.chars() {
            em += metrics.advance_glyph(metrics.encode_character(c as i32)?)?;
        }
        let target = SIZE.min(r.height() * 0.94);
        let width = if em * target > r.width() {
            if raster.is_none() {
                raster = Some(page.to_pixmap(
                    &Matrix::new_scale(scale, scale),
                    &Colorspace::device_gray(),
                    false,
                    true,
                )?);
            }
            room(*r, em * target, areas, raster.as_ref().unwrap(), scale)
        } else {
            r.width()
        };
        // Prefer normal proportions. Condense slightly before reducing height
        // in tight table cells, so the complete label stays readable.
        let size = target.min(width / (em * 0.8));
        let horizontal = (width / (em * size)).min(1.) * 100.;
        let baseline = r.center().y + size * 0.31;
        let (x, y) = inv.transform_xy(r.left(), baseline);
        let (u, v) = inv.transform_xy(r.left() + 1., baseline);
        let (a, b) = (u - x, v - y);
        let label = label
            .replace('\\', "\\\\")
            .replace('(', "\\(")
            .replace(')', "\\)");
        cmds.push_str(&format!("BT {font} {size:.4} Tf {horizontal:.4} Tz {a:.5} {b:.5} {:.5} {a:.5} {x:.4} {y:.4} Tm ({label}) Tj ET\n", -b));
    }
    cmds.push_str("Q\n");
    page.insert_contents(doc, cmds.as_bytes(), true)?;
    Ok(())
}
