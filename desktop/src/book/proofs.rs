//! Check the live publication, then write a PNG for each page in reading order.
use super::{Book, Editor, R, View, ok, paint_page, uid};
use std::{
    fs,
    path::{Path, PathBuf},
};

impl Book<'_> {
    pub(super) fn export_pages(&self, e: &Editor, folder: &Path) -> R<PathBuf> {
        self.guard_publication()?;
        self.work.check_overflow()?;
        // Check all linked fields before creating a partial PNG set.
        for (i, _) in self.work.doc.stories.iter().enumerate().filter(|(_, t)| {
            t.frames
                .iter()
                .any(|f| self.work.paging.order.contains(&f.page))
        }) {
            self.field(i)?;
        }
        let dir = folder.join(format!("Verity-{}", uid()));
        ok(fs::create_dir(&dir))?;
        let v = View {
            size: (1280, 1680),
            scale: 200,
            offset: (0, 0),
            paper_size: crate::paper::counts(),
        };
        let mut out = vec![0; 1280 * 1680];
        for i in 0..self.work.total() {
            paint_page(
                self,
                e,
                (v, &mut out),
                (self.work.paging.order[i], None, true),
            )?;
            let pixels: Vec<u8> = out
                .iter()
                .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
                .collect();
            ok(image::save_buffer(
                dir.join(format!("page-{:02}.png", i + 1)),
                &pixels,
                1280,
                1680,
                image::ColorType::Rgb8,
            ))?;
        }
        Ok(dir)
    }
}
