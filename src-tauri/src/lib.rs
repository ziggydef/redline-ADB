use serde::Serialize;
use std::process::Command;

#[derive(Serialize,Clone)]
struct Device { serial:String, state:String, model:String, product:String }

fn adb(args:&[&str], serial:Option<&str>)->Result<String,String>{
 let mut c=Command::new("adb");
 if let Some(s)=serial { c.args(["-s",s]); }
 let out=c.args(args).output().map_err(|e|format!("Cannot start adb: {e}. Install Android platform-tools."))?;
 if !out.status.success(){return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());}
 Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[tauri::command]
fn list_devices()->Result<Vec<Device>,String>{
 let raw=adb(&["devices","-l"],None)?;
 let mut list=Vec::new();
 for line in raw.lines().skip(1){
  let p:Vec<&str>=line.split_whitespace().collect(); if p.len()<2{continue;}
  let mut model="Unknown".to_string();let mut product="Unknown".to_string();
  for part in p.iter().skip(2){if let Some(v)=part.strip_prefix("model:"){model=v.into();}if let Some(v)=part.strip_prefix("product:"){product=v.into();}}
  list.push(Device{serial:p[0].into(),state:p[1].into(),model,product});
 }
 Ok(list)
}

#[tauri::command]
fn device_overview(serial:String)->Result<serde_json::Value,String>{
 let get=|key:&str|adb(&["shell","getprop",key],Some(&serial));
 let battery=adb(&["shell","dumpsys","battery"],Some(&serial)).unwrap_or_default();
 let storage=adb(&["shell","df","-h","/data"],Some(&serial)).unwrap_or_default();
 let mem=adb(&["shell","cat","/proc/meminfo"],Some(&serial)).unwrap_or_default();
 Ok(serde_json::json!({"model":get("ro.product.model")?,"manufacturer":get("ro.product.manufacturer")?,"android":get("ro.build.version.release")?,"sdk":get("ro.build.version.sdk")?,"build":get("ro.build.display.id")?,"battery":battery,"storage":storage,"memory":mem}))
}

#[tauri::command]
fn list_packages(serial:String,third_party:bool)->Result<Vec<String>,String>{
 let raw=if third_party{adb(&["shell","pm","list","packages","-3"],Some(&serial))?}else{adb(&["shell","pm","list","packages"],Some(&serial))?};
 Ok(raw.lines().filter_map(|x|x.strip_prefix("package:").map(str::to_string)).collect())
}

#[tauri::command]
fn capture_logcat(serial:String,lines:u32)->Result<String,String>{
 let n=lines.clamp(100,10000).to_string();adb(&["logcat","-d","-t",&n],Some(&serial))
}

#[tauri::command]
fn diagnostic(serial:String,command:String)->Result<String,String>{
 let c=command.trim();
 let allowed=["getprop","df -h","df -h /data","free","uptime","date","id","whoami","wm size","wm density","dumpsys battery","dumpsys meminfo","pm list packages","pm list packages -3","cat /proc/meminfo","cat /proc/cpuinfo"];
 if !allowed.contains(&c){return Err("Command blocked: choose a read-only diagnostic command from the approved list.".into());}
 let parts:Vec<&str>=c.split_whitespace().collect();
 let mut args=vec!["shell"];args.extend(parts);adb(&args,Some(&serial))
}

#[cfg_attr(mobile,tauri::mobile_entry_point)]
pub fn run(){tauri::Builder::default().invoke_handler(tauri::generate_handler![list_devices,device_overview,list_packages,capture_logcat,diagnostic]).run(tauri::generate_context!()).expect("error while running REDLINE ADB");}
