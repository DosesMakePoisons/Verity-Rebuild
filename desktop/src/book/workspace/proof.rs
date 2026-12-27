//! Preview a page without editing overlays.
use super::*;

pub(super) fn proof_row(b: &Book, docks: &Workspace, n: usize) -> Vec<Item> {
    [
        ("Back to edit", Do::Preview),
        (
            Step::Previous.labels().0,
            Do::ProofPage(b.step_from(docks, n, Step::Previous)),
        ),
        (
            Step::Next.labels().0,
            Do::ProofPage(b.step_from(docks, n, Step::Next)),
        ),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (name, action))| Item {
        x: 160 + i as i64 * 110,
        w: 105,
        text: name.into(),
        action,
        on: i == 0,
    })
    .collect()
}
impl App<'_> {
    pub(crate) fn proof_click(&mut self) -> R<bool> {
        if let Some(raw) = self.bar.hover
            && raw.1 < i64::from(bar::STRIP)
        {
            self.chrome_click(raw)?;
        } else {
            self.proof_link()?;
        }
        Ok(true)
    }
}
impl Book<'_> {
    pub(super) fn proof(
        &self,
        (e, docks): (&Editor, &Workspace),
        (v, out): (View, &mut [u32]),
        (n, hover): (usize, Option<(i64, i64)>),
    ) {
        let (w, h) = v.size;
        let full = h + bar::MAGAZINE_HEIGHT + bar::FOOT;
        let preview = View::portrait((w, full - bar::STRIP - bar::FOOT));
        let page = &mut out[(w * bar::STRIP) as usize..(w * (full - bar::FOOT)) as usize];
        let proof = self
            .work
            .check_overflow()
            .and_then(|()| self.proof_sheet((e, docks), (preview, page), n));
        if proof.is_err() {
            page.fill(0xf8fafb);
        }
        let mut ui = Chrome {
            v: View {
                size: (w, full),
                scale: 100,
                offset: (0, 0),
                ..v
            },
            e,
            out,
            hover,
        };
        let y = i64::from(full - bar::FOOT);
        ui.v.rect(ui.out, [0, 0, i64::from(w), 40], NIGHT);
        ui.v.rect(ui.out, [0, y, i64::from(w), y + 40], NIGHT);
        ui.text("Preview", (20, 27), (20, 11, true));
        ui.row(proof_row(self, docks, n), 0);
        ui.text(
            &format!(
                "{}     {}",
                self.folio_for(docks, n),
                self.work.section(n).chars().take(45).collect::<String>()
            ),
            (520, 26),
            (15, 11, true),
        );
        if let Err(err) = proof {
            ui.text(
                &format!("Preview unavailable   /   {err}"),
                (24, 105),
                (18, 10, true),
            );
        }
        ui.text("Click contents to jump   /   Click a folio to return   /   Arrow keys to navigate   /   Esc to edit",(20,y+26),(14,11,false));
    }
}
