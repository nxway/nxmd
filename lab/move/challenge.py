"""Disposable, source-pinned diagnostic twin only. Never applied to a packaged/accepted tree."""
from pathlib import Path
import sys
import subprocess as sp
import hashlib
# Use explicit UTF-8 for all source patches.
root=Path(sys.argv[1])
assert sp.check_output(['git','-C',str(root),'rev-parse','HEAD'],text=True).strip()==sys.argv[2]
assert not sp.check_output(['git','-C',str(root),'status','--porcelain'])
p=root/'src/note_move.rs'
b=p.read_text(encoding="utf-8")
assert hashlib.sha256(b.encode()).hexdigest()=='82c93cea4b584979d3662a2d51917065b025f37300e2625d4219d93ac8af7206'
b=b.replace('    before_rename()?;',"""    before_rename()?;
    if std::env::var("MOVE_CONTROL").as_deref()==Ok("race") {
        std::io::Write::write_all(&mut fs::File::create_new(dest)?, b"other app")?;
    }""")
b=b.replace('    crate::portable::plain(dest, false)?;',"""    if matches!(std::env::var("MOVE_CONTROL").as_deref(),Ok("postcheck" | "prior-name")) {
        anyhow::bail!("injected loss of named destination verification after native success");
    }
    crate::portable::plain(dest, false)?;""")
assert b.count("injected loss")==1 and b.count('other app')==1
start=b.index('    let info = buffer.')
end=b.index('\n    Ok(())',start)
x=b[start:b.index('        if SetFileInformationByHandle',start)]
p.write_text(b[:start]+r'''    let original_capacity=buffer.capacity()*size_of::<usize>();
    let variant=std::env::var("MOVE_CONTROL").unwrap_or_default();
''' + x +r'''        let actual=std::slice::from_raw_parts(info.cast::<u8>(),buffer.len()*8);
        let receipt=serde_json::json!({"input":name,"supplied":len,"count":(*info).FileNameLength,
            "original_capacity":original_capacity,"capacity":buffer.capacity()*8,"buffer":actual,
            "header":offset_of!(FILE_RENAME_INFO,FileName),"experiment":variant,"source":identity(file).unwrap()});
        log::info!("NATIVE_INPUT {}",receipt);
        let status=SetFileInformationByHandle(file.as_raw_handle(), FileRenameInfo, info.cast(), len);
        let error=if status==0{Some(std::io::Error::last_os_error())}else{None};
        let mut path=[0u16;32768];
        let n=windows_sys::Win32::Storage::FileSystem::GetFinalPathNameByHandleW(file.as_raw_handle(),path.as_mut_ptr(),32768,0);
        log::info!("NATIVE_RESULT {}",serde_json::json!({"result":status,"error":error.as_ref().and_then(|e|e.raw_os_error()),"after":identity(file).unwrap(),"path":&path[..n.min(32768) as usize]}));
        if let Some(e)=error{return Err(e.into())}
    }''' + b[end:],encoding="utf-8")
p=root/'src/ui.rs'
b=p.read_text(encoding="utf-8")
sample=r'''
    fn sample_move(&self, phase:&str,cx:&App) {
        let tabs=self.tabs.iter().map(|t|{
            let TabContent::Markdown{editor,doc,..}=&t.content else{return serde_json::Value::Null};
            let e=editor.read(cx);
            serde_json::json!({"path":t.path,"document":doc.path,"id":format!("{:?}",editor.entity_id()),
                "offset":e.cursor(),"source":e.committed_text().as_bytes(),"dirty":t.dirty.is_some(),"generation":t.generation,"issue":t.issue})
        }).collect::<Vec<_>>();
        log::info!("APP_MOVE {}",serde_json::json!({"phase":phase,"tabs":tabs,"active":self.active,
           "navigation":self.navigation.is_some(),"back":self.history.available(false),"forward":self.history.available(true),"stored":self.session.tabs}));
    }
'''
assert b.count('    fn move_note(')==1
b=b.replace('    fn move_note(',sample+'\n    fn move_note(').replace('        self.new_path(NewPath::Move','        self.sample_move("before",cx);\n        self.new_path(NewPath::Move')
w="                    if this.vault_id != vault_id {"
i=b.index(w,b.index("log::info!(\"dialog {kind:?} completed"))
b=b[:i]+"""                    if matches!(kind,NewPath::Move) {
                        match std::env::var("MOVE_CONTROL").unwrap().as_str(){
                            "stale-vault" => this.install_vault(vault.clone(),window,cx),
                            "stale-editor" => {
                                let editor=this.tabs[this.active].editor().unwrap().clone();
                                editor.update(cx,|e,cx| e.replace_range(0..0,"changed",cx));
                            }
                            _=>{}
                        }
                    }
"""+b[i:]
i=b.index('                cx.notify();',b.index('log::error!("dialog operation failed:'))
p.write_text(b[:i]+'                this.sample_move("callback",cx);\n'+b[i:],encoding="utf-8")
