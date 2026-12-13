"""Research only. Serialized reactor, virtual monotonic ms, real disposable files.
One writer, final compare + replace is a non-yielding section. No CAS claim.
"""
import json, os, stat, secrets
from pathlib import Path

class Conflict(Exception):
    pass

def stamp(path, directory=False):
    s = path.lstat()
    if (getattr(s,'st_file_attributes',0) & 1024 or
        not (stat.S_ISDIR(s.st_mode) if directory else stat.S_ISREG(s.st_mode) and s.st_nlink == 1)):
        raise Conflict('redirect or alias')
    return (s.st_dev, s.st_ino)

def snapshot(path):
    try:
        ident = stamp(path)
    except FileNotFoundError:
        return None
    with path.open('rb') as f:
        blob = f.read(4*1024*1024+1)
    if len(blob)>4*1024*1024 or ident != stamp(path):
        raise Conflict('limit or changed while sampling')
    return ident, blob

class Lease:
    """Process lifetime control, external to the replaceable folder."""
    def __init__(self, path):
        self.f = path.open('a+b')
        try:
            if os.name == 'nt':
                import msvcrt
                self.f.seek(0)
                msvcrt.locking(self.f.fileno(),msvcrt.LK_NBLCK,1)
            else:
                import fcntl
                fcntl.flock(self.f, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except Exception:
            self.f.close()
            raise

    def close(self):
        self.f.close()

class Publisher:
    backoff=(100,350,1000,3000)
    def __init__(self, root, validate):
        self.path = root/'session.json'
        self.parent = stamp(root,True)
        self.old = snapshot(self.path)
        self.validate = validate
        if self.old:
            validate(self.old[1])
        self.latest = self.active = self.due = self.first = None
        self.seq = self.ack = self.retry = self.attempts = self.pubs = self.ticket = 0
        self.message = 'saved'
        self.error = None

    @property
    def timer(self):
        # Even two arms for the same intent and deadline are distinct.
        return None if self.due is None else (self.seq, self.due, self.ticket)

    def arm(self, deadline):
        self.ticket += 1
        self.due = deadline

    def retry_or_block(self, now):
        if self.retry == len(self.backoff):
            self.message = 'blocked'
            self.due = None
        else:
            self.message = 'retry'
            self.arm(now + self.backoff[self.retry])
            self.retry += 1

    def offer(self, now, value):
        raw = json.dumps(value,ensure_ascii=False,allow_nan=False,separators=(',',':')).encode()
        self.validate(raw)
        self.seq += 1
        self.latest = self.seq, raw
        if self.first is None:
            self.first = now
        if self.message == 'retry':
            # Transfer an existing deadline without extending the failure episode.
            self.arm(self.due)
        elif self.message not in ('conflict','blocked'):
            self.message = 'pending'
            self.arm(min(now+150,self.first+1000))
        return self.seq

    def check_parent(self):
        if self.parent != stamp(self.path.parent,True):
            raise Conflict('directory replaced')

    def check(self):
        self.check_parent()
        if self.old != snapshot(self.path):
            raise Conflict('file externally changed')

    def fire(self, now, expected, hook=lambda *_:None):
        # Only the current arm can spend the deadline.
        if (self.active or not self.latest or self.due is None or now<self.due
                or expected != self.timer):
            return False
        gen, raw = self.latest
        self.attempts += 1
        self.active = gen,self.attempts
        ticket = self.active
        self.message = 'publishing'
        self.due = None
        tmp = identity = None
        try:
            self.check()
            hook('create')
            # CPython 3.12 mkstemp can loop on denied add-file on Windows.
            # One random O_EXCL name per attempt, no internal retries.
            name = self.path.parent/('.research-'+secrets.token_hex(16))
            fd = os.open(name,os.O_CREAT|os.O_EXCL|os.O_WRONLY|getattr(os,'O_BINARY',0),0o600)
            tmp = Path(name)
            with os.fdopen(fd,'wb') as f:
                identity = stamp(tmp)
                hook('created')
                f.write(raw)
                hook('written')
                f.flush()
                hook('flush')
                os.fsync(f.fileno())
                hook('synced')
            hook('replace')
            self.check()
            if snapshot(tmp) != (identity,raw):
                raise Conflict('changed temporary')
            if gen != self.seq:
                # A consumed retry cannot be reused. No replacement succeeded,
                # so the retry budget and previous error still apply.
                if self.retry:
                    self.retry_or_block(now)
                return False
            os.replace(tmp,self.path)
            tmp = None
            self.old = (identity,raw)
            self.pubs += 1
            hook('published')
            return self.finish(ticket)
        except Conflict as e:
            self.message = 'conflict'
            self.error = str(e)
            self.due = None
        except OSError as e:
            self.error = [e.errno,getattr(e,'winerror',None),str(e.strerror)]
            transient = getattr(e,'winerror',0) in (5,32,33) or e.errno in (13,16)
            if transient:
                self.retry_or_block(now)
            else:
                self.message = 'blocked'
                self.due = None
        finally:
            self.active = None
            if tmp is not None:
                try:
                    self.check_parent()
                    if stamp(tmp) == identity:
                        tmp.unlink()
                except (OSError,Conflict):
                    self.message = 'conflict'
                    self.due = None
        return False

    def finish(self, ticket):
        if self.active != ticket or ticket[0] <= self.ack:
            return False
        self.ack = ticket[0]
        # A real replacement ends the failure episode. An offer after replace
        # already armed its own deadline. Never consume that newer state.
        self.retry = 0
        self.error = None
        if self.seq == self.ack:
            self.latest = self.first = self.due = None
            self.message = 'saved'
        return True

    def tick(self,now,hook=lambda *_:None):
        return self.fire(now,self.timer,hook)

    def manual(self,now):
        if not self.latest or self.active or self.message=='conflict':
            return False
        self.retry = 0
        self.arm(now)
        return self.tick(now)

    def close(self,now,discard=False):
        if self.active:
            return 'wait'
        if not self.latest:
            return 'clean'
        if discard:
            self.latest = self.first = self.due = None
            self.message = 'discarded'
            return 'explicit workspace discard'
        if self.message == 'pending':
            self.arm(now)
            self.tick(now)
        return 'veto with choices' if self.latest else 'clean'
