"""Build a disposable long-story test from the authoritative app and pinned core."""
from pathlib import Path
import os
import shutil
import subprocess
import sys
here=Path(__file__).resolve().parent
out=Path(sys.argv[1]).resolve()
subprocess.run([sys.executable, "-B", here.parent / "prepare.py", out],check=True)
os.chdir(out/"app")
shutil.copyfile(here/"long.rs","src/editor/long.rs")

def edit(file,old,new):
 p=Path(file)
 s=p.read_text(encoding="utf8")
 assert old in s
 p.write_text(s.replace(old,new,1),encoding="utf8")
edit('../core/crates/door/src/lib.rs','impl Capture {','''impl Capture {
    /// Isolated in-memory page fixture for composition tests only. No persistence.
    pub fn long_fixture(self,n:usize)->(Self,Vec<verity_document::Identity>){
        use verity_document::{Change,Identity,Outcome,PageSize};
        let Pages::Walk(mut doc)=self.pages else {panic!("open without index")};
        let owner=Identity::STARTING_DOCKET;
        let size=PageSize{width:story::measure::Length::new(640).unwrap(), height:story::measure::Length::new(840).unwrap()};
        for _ in 0..n{
            let Outcome::Done(next,_,_)=doc.apply(Change::AddPage(owner,0,size)).unwrap() else {panic!("page")};
            doc=next;
        }
        let pages=doc.row(owner).unwrap().order().take(n).collect::<Vec<_>>();
        assert_eq!(pages.len(),n);
        (Self{pages:Pages::Indexed(PageLinks::new(doc)),..self},pages)
    }
''')
edit('src/editor/publication.rs','        let mut frames = vec![];', '''        Self::restore_for(cap,t,slot)
    }
    pub(super) fn restore_for(cap:&'a Capture,t:&Text,slot:impl Fn(usize)->Result<Identity,String>)->Result<Self,String>{
        let mut frames = vec![];''')
edit('src/editor/publication.rs','let destination = slot(i)?;', 'let destination = self.plan.frames()[i].page;')
edit('src/editor.rs','mod publication;', 'mod publication;\n#[cfg(test)] mod long;')

