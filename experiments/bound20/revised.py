"""Windows fixture host. One trusted folder, one pending decision per book."""
import json, os, sqlite3, subprocess, sys, shutil, uuid
from pathlib import Path
assert __debug__
here=Path(__file__).resolve().parent
import contextlib, ctypes, msvcrt
from ctypes import wintypes as w
@contextlib.contextmanager
def pin(p,share=3):
    create=ctypes.WinDLL('kernel32',use_last_error=True).CreateFileW
    create.argtypes=[w.LPCWSTR,w.DWORD,w.DWORD,ctypes.c_void_p,w.DWORD,w.DWORD,w.HANDLE]
    create.restype=w.HANDLE
    handle=create(str(p),0x80000000,share,None,3,0,None)
    if handle==ctypes.c_void_p(-1).value:raise ctypes.WinError(ctypes.get_last_error())
    with os.fdopen(msvcrt.open_osfhandle(handle,os.O_RDONLY|os.O_BINARY),'rb') as f:yield f
root=Path(sys.argv[1]).resolve()
exe=root/'target/debug/examples/bound20.exe'
fixture=root/'crates/record/tests/fixtures/atlas.bin'
original=fixture.read_bytes()
def key(f):
    s=os.fstat(f.fileno())
    assert s.st_dev and s.st_ino
    return str((s.st_dev,s.st_ino)) if s.st_nlink==1 else None
def connect(db):
    c=sqlite3.connect(db.as_uri()+'?mode=rw',uri=True,isolation_level=None,timeout=.2)
    c.execute('pragma synchronous=FULL')
    return c
def read(p):
    r=subprocess.run([exe,'read',p,'x'],text=True,capture_output=True,timeout=10)
    if r.returncode:return None
    tag,n,size,seal,title,author=r.stdout.strip().split()
    assert tag=='read'
    return [int(n),int(size),seal,bytes.fromhex(title).decode(),bytes.fromhex(author).decode()]
def reopen(db):
    q=subprocess.Popen([exe,'directory',db,'x'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
    assert q.stdout.readline().strip()=='held'
    try:return inspect_book(db)
    finally:q.communicate('release\n',timeout=5)
def inspect_book(db):
    c=connect(db)
    c.execute("update work set phase='expired' where phase='ready'")
    obj,phase,before,after=c.execute('select obj,phase,prior,result from work').fetchone()
    c.close()
    p=db.parent/'Atlas'
    try:
        with pin(p,1) as f:
            if key(f)!=obj:return 'select-again'
            now=read(p)
            if now is None:return 'inspect'
            if after and now==json.loads(after):
                c=connect(db)
                c.execute("update work set phase='seen' where phase='entered'")
                c.close()
                return 'present'
            if now!=json.loads(before):return 'changed'
            return {'entered':'unknown','seen':'restored'}.get(phase,phase)
    except OSError as e:
        return 'busy' if getattr(e,'winerror',None) in (32,33) else 'unavailable'
if sys.argv[2]=='reopen':
    print(reopen(Path(sys.argv[3])))
    sys.exit()
out=root/sys.argv[2]
assert sys.argv[2].isalnum()
out.mkdir()
def log(*a):
    with (out/'events.log').open('a') as f:print(*a,file=f)
def send(q,msg):
    q.stdin.write(msg+'\n')
    q.stdin.flush()
def launch(p,title):
    q=subprocess.Popen([exe,'guard',p,title],text=True,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    ready=q.stdout.readline().strip()
    assert ready.startswith('ready '),ready
    return q,ready
def finish(q,msg,code=0):
    s,e=q.communicate(msg+'\n',timeout=10)
    assert q.returncode==code,(s,e)
    log('exit',code,s.strip(),e[:130])
    return s.strip()
def plan(q):
    send(q,'confirm')
    line=q.stdout.readline().strip()
    log('reservation',line)
    assert line.startswith('plan '),line
    _,n,start,end,seal=line.split()
    return int(n),int(start),int(end),seal
class Book:
    def __init__(self,d,title='Delta'):
        d.mkdir(parents=True)
        self.p=d/'Atlas'
        self.db=d/'work.db'
        self.id=uuid.uuid4().hex
        shutil.copyfile(fixture,self.p)
        self.title=title
        with pin(self.p,3) as f:
            self.obj=key(f)
            if not self.obj:raise ValueError('select an ordinary book')
            self.before=read(self.p)
            assert self.before[0]==2 and self.before[3:]==['Atlas','Ada']
            self.q,ready=launch(self.p,title)
            assert ready.split()==['ready','2',str(self.before[1]),self.before[2],title.encode().hex(),'Mira'.encode().hex(),str(self.p).encode().hex()]
            with pin(self.p,3) as current:assert key(current)==self.obj
        c=sqlite3.connect(self.db)
        c.execute('create table work(id text primary key,obj text,phase text,prior text,title text,result text)')
        c.execute("insert into work values(?,?,'ready',?,?,null)",(self.id,self.obj,json.dumps(self.before),title))
        c.commit()
        c.close()
        log(d,'review',ready,'author=Mira actor=1 time=712')
    def reserve(self,lost=False):
        if lost:
            send(self.q,'lose')
            _,n,start,end,seal=self.q.stdout.readline().split()
            n,start,end=map(int,(n,start,end))
        else:n,start,end,seal=plan(self.q)
        assert start==self.before[1] and n==3
        self.result=[n,end,seal,self.title,'Mira']
    def _record(self,ticket=None):
        with pin(self.p,3) as f:
            if key(f)!=self.obj:return False
            c=connect(self.db)
            try:
                changed=c.execute("update work set phase='entered',result=? where id=? and obj=? and phase='ready' and prior=? and title=?",
                    (json.dumps(self.result),ticket or self.id,self.obj,json.dumps(self.before),self.title)).rowcount
                log('entry',self.p,changed)
                return changed==1
            finally:c.close()
    def check(self,status):
        for i in range(2):
            r=subprocess.check_output([sys.executable,'-B',__file__,root,'reopen',self.db],text=True,timeout=10).strip()
            log('restart',self.p,r)
            assert r==status,(r,status)
        if hasattr(self,'result') and self.p.exists() and status not in ['busy','select-again']:
            assert not self._record()
    def approve(self,ticket,cut=''):
        if ticket!=self.id or self.q.poll() is not None:return 'inactive'
        self.reserve(cut=='lost')
        try:
            if cut=='expiry':self.check('busy')
            if not self._record():
                finish(self.q,'drop')
                return 'expired'
            if cut=='unclear':raise sqlite3.OperationalError('simulated missing commit reply')
            if cut=='exit':
                self.q.kill()
                self.q.communicate(timeout=10)
                return 'stopped'
            if cut=='late':self.check('busy')
            if cut=='timeout':
                assert self.q.stdout.readline().strip()=='expired'
                self.q.wait(timeout=5)
                return 'expired-after-entry'
        except sqlite3.OperationalError as e:
            finish(self.q,'drop')
            log('decision unavailable',str(e))
            return 'inspect'
        if cut=='lost':
            finish(self.q,'publish',42)
            return 'inspect'
        response=finish(self.q,'publish')
        if not response.startswith('accepted 3 '):return 'inspect'
        assert read(self.p)==self.result
        print('reserve_to_return_us',response.split()[-1])
        return 'accepted'
def pair(label):
    print('CASE',label,flush=True)
    return Book(out/label/'A'),Book(out/label/'B','Second')
def cancel(b):
    c=connect(b.db)
    assert c.execute("update work set phase='cancelled' where phase='ready'").rowcount==1
    c.close()
    assert finish(b.q,'cancel')=='cancelled' and b.p.read_bytes()==original
for label in ('cross','expiry','lock','unclear','exit','late','lost','timeout','copy','restore','partial','spaces'):
    a,b=pair(label)
    if label=='spaces':
        cancel(a)
        a=Book(out/label/'C','Morning Atlas')
    if label=='cross':
        assert b.approve(a.id)=='inactive'
        assert a.approve(b.id)=='inactive'
        assert b.p.read_bytes()==original
    if label=='lock':
        blocker=connect(a.db)
        blocker.execute('begin immediate')
    try:outcome=a.approve(a.id,label)
    finally:
        if label=='lock':blocker.close()
    assert outcome=={'expiry':'expired','lock':'inspect','unclear':'inspect','exit':'stopped','lost':'inspect','timeout':'expired-after-entry'}.get(label,'accepted'),outcome
    assert a.approve(a.id)=='inactive'
    if label in ('expiry','lock','unclear','exit','timeout'):
        a.check('expired' if label in ('expiry','lock') else 'unknown')
        assert a.p.read_bytes()==original
    elif label=='partial':
        shutil.copyfile(a.p,a.p.with_name('full'))
        a.p.write_bytes(a.p.read_bytes()[:-1])
        shortened=a.p.read_bytes()
        a.check('inspect')
        assert a.p.read_bytes()==shortened
    else:
        a.check('present')
        if label=='copy':
            a.p.rename(a.p.with_name('retained'))
            shutil.copyfile(a.p.with_name('retained'),a.p)
            a.check('select-again')
        if label=='restore':
            a.p.write_bytes(original)
            a.check('restored')
    cancel(b)
    assert read(b.p)==b.before
    print('PASS',label)
assert fixture.read_bytes()==original
