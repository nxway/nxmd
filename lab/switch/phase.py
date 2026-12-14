"""Insert timestamps only, in a disposable Windows compilation tree."""
import pathlib, subprocess, sys
source = {"B":"7bc73a77eb8ac85491798231aef0f7963ece6e83",
          "E":"a0b0a9e6b902d672546faaeaddd55431db723081"}
variant=sys.argv[1]
root=pathlib.Path(sys.argv[2])
def git(*args):
    return subprocess.check_output(['git',*args],cwd=root).decode().strip()
assert git('rev-parse','HEAD')==source[variant] and not git('status','--porcelain')
def log(label):
    return f'log::info!("SW {variant} {label}");'
def put(path,who,before='',after=''):
    p=root/'src'/path
    raw=p.read_bytes()
    nl='\r\n' if b'\r\n' in raw else '\n'
    body=raw.decode('utf-8').replace('\r\n','\n')
    assert body.count(who)==1, (path,who,body.count(who))
    body=body.replace(who, (before+'\n' if before else '')+who+ ('\n'+after if after else ''))
    p.write_bytes(body.replace('\n',nl).encode('utf-8'))
u='ui.rs'
put(u,'match this.portable.open_vault(p) {',log('resolve'))
put(u,'this.install_vault(v, window, cx);',log('resolved'),log('installed'))
put(u,'this.refresh();\n                                    this.persist();',log('refresh'),log('switch-done'))
put(u,'self.catalog_revision = snapshot.revision;',after='log::info!("SW UI epoch={:?} ready={} revision={}",self.vault_id,snapshot.ready,snapshot.revision);')
put(u,'self.sidebar = !self.sidebar;',log('shortcut'))
put(u,'self.publisher.change(&self.portable, &self.session);',log('persist'),log('persisted'))
n='ui/navigation.rs'
put(n,'self.catalog = Some(nxmd::catalog::Catalog::new(vault.clone()));',log('assign'),log('assigned'))
if variant=='E':
    put(n,'self.mount_explorer();',log('identity'),log('mounted'))
    put(u,'self.restore_folders(self.vault_id, &snapshot);',log('restore'),log('restored'))
c='catalog.rs'
put(c,'pub fn new(vault: Vault) -> Self {',after='log::info!("SW creating root={}",vault.root.display());')
put(c,'let worker = thread::spawn(move || {',after='log::info!("SW worker root={}",vault.root.display());')
put(c,'publish(&mut state, &output, true);','log::info!("SW publishing root={}",vault.root.display());','log::info!("SW ready root={}",vault.root.display());')
put(c,'let entries = match v.entries(dir) {','log::info!("SW entries root={} dir={}", v.root.display(),dir.display());')
put(c,'state.unreadable.remove(dir);','log::info!("SW listed root={} dir={} count={}", v.root.display(),dir.display(),entries.len());')
put(c,'// Dropping RecommendedWatcher closes','log::info!("SW leaving root={}",vault.root.display());')
put(c,'self.stop.store(true, Ordering::Relaxed);',log('cancel'))
put(c,'let _ = worker.join();',log('join'),log('joined'))
v='vault.rs'
put(v,'out.sort_by_cached_key(|e| {','log::info!("SW sorting root={} dir={} count={}",self.root.display(),dir.display(),out.len());')
p='portable/publication.rs'
put(p,'let bytes = '+('serde_json::to_vec_pretty(session);' if variant=='B' else 'config::encode(session, self.folders.as_deref());'),log('encode'),log('encoded'))
put(p,'tmp.as_file().sync_all()?;',log('sync'),log('synced'))
put(p,'drop(file);',log('replaced'))
print('Diagnostic-only additions',git('diff','--stat'))
