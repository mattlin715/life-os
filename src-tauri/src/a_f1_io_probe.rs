//! Bounded, read-only snapshot after the original IO error lost its errno.
//! Never initializes, syncs, copies, changes permissions or opens SQLite.
use super::*;
use std::collections::BTreeMap;

#[derive(Clone,PartialEq,Eq)]
struct Stamp(u64,u64,u32,u32,u32,u64,u64);
fn stamp(m:&fs::Metadata)->Stamp {Stamp(m.dev(),m.ino(),m.uid(),m.gid(),m.mode(),m.nlink(),m.len())}
fn error(stage:&str,e:std::io::Error)->String {
    let kind=match e.raw_os_error() {Some(n) if (0..=4095).contains(&n)=>format!("e{n}"),
        _=>match e.kind(){std::io::ErrorKind::NotFound=>"missing",std::io::ErrorKind::PermissionDenied=>"denied",_=>"io"}.into()};
    format!("a_diag_preserved:{stage}:{kind}")
}
fn inventory(root:&Path)->Result<BTreeMap<u8,Stamp>,String> {
    let names=[LOCK.to_string(),DB.to_string(),RECEIPT.to_string(),".v15-a-init.pending.db".into(),
        ".v15-a-init.pending.receipt.json".into(),format!("{DB}-journal")];
    let mut out=BTreeMap::new();
    let mut entries=fs::read_dir(root).map_err(|e|error("inventory",e))?;
    for _ in 0..7 {
        let Some(entry)=entries.next() else{return Ok(out)};
        let entry=entry.map_err(|e|error("entry",e))?;let name=entry.file_name();
        let index=names.iter().position(|s|std::ffi::OsStr::new(s)==name)
            .ok_or_else(||"a_diag_preserved:unknown_entry".to_owned())?;
        let m=fs::symlink_metadata(entry.path()).map_err(|e|error("file_meta",e))?;
        if !m.is_file() || m.file_type().is_symlink() {return Err("a_diag_preserved:file_shape".into());}
        out.insert(1u8<<index,stamp(&m));
    }
    Err("a_diag_preserved:inventory_limit".into())
}
#[cfg(any(target_os="android",target_os="linux"))]
fn read_file(path:&Path,cap:u64,stage:&str)->Result<(Vec<u8>,Stamp),String> {
    let before=fs::symlink_metadata(path).map_err(|e|error(stage,e))?;
    if !before.is_file() || before.file_type().is_symlink() || before.nlink()!=1
        || before.permissions().mode()&0o077!=0 || before.len()>cap {
        return Err(format!("a_diag_preserved:{stage}:shape"));
    }
    let file=OpenOptions::new().read(true).custom_flags(0o400000|0o4000).open(path).map_err(|e|error(stage,e))?;
    let identity=stamp(&before);
    if stamp(&file.metadata().map_err(|e|error(stage,e))?)!=identity {return Err("a_diag_preserved:changed".into());}
    let mut bytes=Vec::new();(&file).take(cap+1).read_to_end(&mut bytes).map_err(|e|error(stage,e))?;
    if bytes.len() as u64>cap || stamp(&fs::symlink_metadata(path).map_err(|e|error(stage,e))?)!=identity
        || stamp(&file.metadata().map_err(|e|error(stage,e))?)!=identity {return Err("a_diag_preserved:changed".into());}
    Ok((bytes,identity))
}
fn record(bytes:&[u8])->&'static str {
    if bytes.is_empty(){return "empty";}
    let Ok(text)=std::str::from_utf8(bytes) else{return "invalid"};
    let lines:Vec<_>=text.lines().collect();
    if !(1..=2).contains(&lines.len()) || !text.ends_with('\n'){return "invalid";}
    let Ok(first)=serde_json::from_str::<Value>(lines[0]) else{return "invalid"};
    if first["stage"]!="intent" || first["format"]!="life-os/a-lock-only-completion-20261205/1"
        || first["application_id"]!=APP || first["root_leaf"]!=LEAF {return "unknown";}
    if lines.len()==1{return "intent";}
    let Ok(last)=serde_json::from_str::<Value>(lines[1]) else{return "invalid"};
    match last["stage"].as_str(){Some("published")=>"published",
        Some("stopped") if last["code"]=="a_io_preserved"=>"stopped_io",
        Some("stopped")=>"stopped",_=>"unknown"}
}

#[cfg(any(target_os="android",target_os="linux"))]
fn read_header(path:&Path,expected:&Stamp,uid:u32,stage:&str)->Result<bool,String> {
    let m=fs::symlink_metadata(path).map_err(|e|error(stage,e))?;
    if m.uid()!=uid || m.nlink()!=1 || m.permissions().mode()&0o077!=0 || !m.is_file() || m.file_type().is_symlink() {
        return Err(format!("a_diag_preserved:{stage}:shape"));
    }
    let f=OpenOptions::new().read(true).custom_flags(0o400000|0o4000).open(path).map_err(|e|error(stage,e))?;
    if &stamp(&f.metadata().map_err(|e|error(stage,e))?)!=expected{return Err("a_diag_preserved:changed".into());}
    let mut bytes=Vec::new();(&f).take(100).read_to_end(&mut bytes).map_err(|e|error(stage,e))?;
    Ok(bytes.len()==100 && &bytes[..16]==b"SQLite format 3\0" && u32::from_be_bytes(bytes[60..64].try_into().unwrap())==VERSION as u32)
}
#[cfg(any(target_os="android",target_os="linux"))]
fn read_receipt(path:&Path,uid:u32,stage:&str)->Result<bool,String> {
    if fs::symlink_metadata(path).map_err(|e|error(stage,e))?.uid()!=uid {
        return Err(format!("a_diag_preserved:{stage}:owner"));
    }
    let (bytes,_)=read_file(path,16384,stage)?;
    Ok(serde_json::from_slice::<FreshReceipt>(&bytes).map(|r|r.application_id==APP && r.contract_id==CONTRACT && r.schema_version==VERSION).unwrap_or(false))
}

#[cfg(any(target_os="android",target_os="linux"))]
fn inspect(control:&ControlledSyntheticRoot)->Result<String,String> {
    let root=&control.root;
    root_path::check(root,root_path::Stage::Preflight)?;
    let rm=fs::symlink_metadata(root).map_err(|e|error("root_meta",e))?;
    if !rm.is_dir() || rm.permissions().mode()&0o077!=0 {return Err("a_diag_preserved:root_shape".into());}
    let before=inventory(root)?;let flags=before.keys().copied().fold(0u8,|a,b|a|b);
    let zeros=before.iter().filter(|(_,s)|s.6==0).fold(0u8,|a,(b,_)|a|b);
    // Exclusion uses a read-only handle to the original file. No new lock/file.
    let _lock=if let Some(s)=before.get(&1) {
        if s.2!=rm.uid() || s.3!=rm.gid() || s.4&0o7777!=0o600 || s.5!=1 || s.6!=0 {
            return Err("a_diag_preserved:lock_shape".into());
        }
        let f=OpenOptions::new().read(true).custom_flags(0o400000|0o4000).open(root.join(LOCK)).map_err(|e|error("lock_open",e))?;
        if &stamp(&f.metadata().map_err(|e|error("lock_meta",e))?)!=s {return Err("a_diag_preserved:changed".into());}
        file_lock::try_lock(&f).map_err(|e|match e {
            std::fs::TryLockError::WouldBlock=>"a_diag_preserved:lock_busy".into(),
            std::fs::TryLockError::Error(e)=>error("lock_probe",e)})?;
        Some(f)
    }else{None};
    let marker=root.parent().ok_or_else(||"a_diag_preserved:root_shape".to_owned())?.join(init_repair::RECORD);
    let (record_state,record_identity)=match fs::symlink_metadata(&marker) {
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>("absent",None),
        Err(e)=>return Err(error("record_meta",e)),
        Ok(m)=>{
            if m.uid()!=rm.uid(){return Err("a_diag_preserved:record_owner".into());}
            let (bytes,s)=read_file(&marker,16384,"record_read")?;(record(&bytes),Some(s))
        }
    };
    let header=if let Some(s)=before.get(&2){read_header(&root.join(DB),s,rm.uid(),"db_read")?}else{false};
    let pending_header=if let Some(s)=before.get(&8){read_header(&root.join(".v15-a-init.pending.db"),s,rm.uid(),"pending_db_read")?}else{false};
    let receipt=if before.contains_key(&4){read_receipt(&root.join(RECEIPT),rm.uid(),"receipt_read")?}else{false};
    let pending_receipt=if before.contains_key(&16){read_receipt(&root.join(".v15-a-init.pending.receipt.json"),rm.uid(),"pending_receipt_read")?}else{false};
    if inventory(root)?!=before || stamp(&fs::symlink_metadata(root).map_err(|e|error("root_meta",e))?)!=stamp(&rm) {
        return Err("a_diag_preserved:changed".into());
    }
    let after=match fs::symlink_metadata(&marker){Ok(m)=>Some(stamp(&m)),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>None,Err(e)=>return Err(error("record_meta",e))};
    if after!=record_identity{return Err("a_diag_preserved:changed".into());}
    Ok(format!("a_diag_preserved:f{flags}:z{zeros}:e_{record_state}:h{}:p{}:c{}:q{}",u8::from(header),u8::from(pending_header),u8::from(receipt),u8::from(pending_receipt)))
}
pub(super) fn code(control:&ControlledSyntheticRoot)->String {
    #[cfg(any(target_os="android",target_os="linux"))]
    {inspect(control).unwrap_or_else(|e|e)}
    #[cfg(not(any(target_os="android",target_os="linux")))]
    {let _=control;"a_diag_preserved:platform".into()}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn probe_codes_never_include_path_or_arbitrary_os_message() {
        assert_eq!(error("record_read",std::io::Error::from_raw_os_error(13)),"a_diag_preserved:record_read:e13");
        assert_eq!(error("db_read",std::io::Error::other("/private/content secret")),"a_diag_preserved:db_read:io");
        assert_eq!(record(b"/private/content"),"invalid");
    }
}
