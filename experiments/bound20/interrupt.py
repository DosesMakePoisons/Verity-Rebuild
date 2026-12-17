"""Dedicated fixture build. Stop after the first half of one native append."""
from pathlib import Path
import subprocess,shutil,sys
here=Path(__file__).resolve().parent
base=Path(sys.argv[1]).resolve()
root=base/'midwrite2'
root.mkdir()
subprocess.run(['tar','-xf',base/'base.tar','-C',root],check=True)
subprocess.run(['git','apply',here/'experiment.diff'],cwd=root,check=True)
example=Path('crates/door/examples/bound20.rs')
(root/example).parent.mkdir(parents=True,exist_ok=True)
shutil.copyfile(base/example,root/example)
p=root/'crates/record/src/append_io.rs'
s=p.read_text()
mark='    if let Err(initial) = write_part(&mut file, &bytes, &mut count, storage) {'
assert s.count(mark)==1
p.write_text(s.replace(mark,'''    if std::env::var_os("VERITY_FIXTURE_HALF_WRITE").is_some() {
        std::io::Write::write_all(&mut file, &bytes[..bytes.len()/2]).unwrap();
        file.sync_all().unwrap();
        std::process::exit(74);
    }
'''+mark))
subprocess.run(['cargo','build','--offline','--locked','-p','verity-door','--example','bound20'],cwd=root,check=True)
driver=(here/'revised.py').read_text()
cases="for label in ('cross'"
publish="        response=finish(self.q,'publish')"
assert driver.count(cases)==1
driver=driver.split(cases)[0]
assert driver.count(publish)==1
driver=driver.replace(publish,"""        finish(self.q,'publish',74)
        return 'interrupted'""")
driver+="""
os.environ['VERITY_FIXTURE_HALF_WRITE']='1'
a,b=pair('partial')
assert a.approve(a.id)=='interrupted'
assert a.approve(a.id)=='inactive'
saved=a.p.read_bytes()
whole=(root.parent/'Revised/late/A/Atlas').read_bytes()
assert len(saved)==len(original)+(len(whole)-len(original))//2
assert whole.startswith(saved) and saved.startswith(original)
a.check('inspect')
assert a.p.read_bytes()==saved
cancel(b)
print('PASS two fresh launches preserved',len(saved),'bytes, prior',len(original),'expected',len(whole))
"""
(root/'cut.py').write_text(driver)
subprocess.run([sys.executable,'-B',root/'cut.py',root,'Stopped'],check=True)
