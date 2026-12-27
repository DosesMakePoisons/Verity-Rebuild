//! Shared object eligibility for the ribbon, search, menus and dispatch.
//! Reads the current page and selection, and answers or refuses.
use crate::book::{Book, Object, ObjectAction, ObjectKind, R};

impl Object {
    pub(in crate::book) fn kind(&self) -> ObjectKind {
        if self.insert.is_some() {
            ObjectKind::Insert
        } else if self.asset.is_some() {
            ObjectKind::Picture
        } else {
            ObjectKind::Shape
        }
    }
    pub(in crate::book) fn picture(&self) -> bool {
        self.kind() == ObjectKind::Picture
    }
}
impl Book<'_> {
    fn object_info(&self, i: usize) -> Option<(ObjectKind, bool)> {
        let page = &self.work.doc.pages[self.page];
        let o = page.objects.get(i)?;
        Some((o.kind(), page.shared.contains_key(&o.id)))
    }
    pub(in crate::book) fn check_object(&self, i: usize, action: ObjectAction) -> R<()> {
        let (kind, linked) = self.object_info(i).ok_or("Object is no longer available")?;
        Ok(kind.check(linked, action)?)
    }
    pub(in crate::book) fn object_actions(&self, i: usize) -> impl Iterator<Item = ObjectAction> {
        self.object_info(i)
            .into_iter()
            .flat_map(|(kind, linked)| kind.actions(linked))
    }
    pub(in crate::book) fn object_target(&self, action: ObjectAction) -> R<usize> {
        let i = self.single_art().ok_or("Select one object")?;
        self.check_object(i, action)?;
        Ok(i)
    }
}
