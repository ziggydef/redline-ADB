use serde::Serialize;
use std::process::Command;
use std::path::PathBuf;

fn adb_binary()->PathBuf{
 let mut candidates:Vec<PathBuf>=Vec::new();
 if let Ok(p)=std::env::var("REDLINE_ADB_PATH"){candidates.push(PathBuf::from(p));}
 if let Some(path)=std::env::var_os("PATH"){for dir in std::env::split_paths(&path){candidates.push(dir.join("adb"));}}
 candidates.extend([PathBuf::from("/usr/bin/adb"),PathBuf::from("/usr/local/bin/adb"),PathBuf::from("/snap/bin/adb")]);
 if let Ok(home)=std::env::var("HOME"){candidates.push(PathBuf::from(&home).join("Android/Sdk/platform-tools/adb"));candidates.push(PathBuf::from(&home).join("Android/sdk/platform-tools/adb"));}
 candidates.into_iter().find(|p|p.is_file()).unwrap_or_else(||PathBuf::from("adb"))
}

#[derive(Serialize,Clone)]
struct Device { serial:String, state:String, model:String, product:String }

fn adb(args:&[&str], serial:Option<&str>)->Result<String,String>{
 let bin=adb_binary(); let mut c=Command::new(&bin);
 if let Some(s)=serial { c.args(["-s",s]); }
 let out=c.args(args).output().map_err(|e|format!("Cannot start ADB at {}: {e}. Install Android platform-tools (adb) or set REDLINE_ADB_PATH.",bin.display()))?;
 if !out.status.success(){return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());}
 Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}
fn valid_package(p:&str)->bool{
 !p.is_empty() && p.len()<=255 && p.split('.').all(|x|!x.is_empty() && x.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'))
}
#[tauri::command]
fn list_devices()->Result<Vec<Device>,String>{
 let raw=adb(&["devices","-l"],None)?;let mut list=Vec::new();
 for line in raw.lines().skip(1){let p:Vec<&str>=line.split_whitespace().collect();if p.len()<2{continue;}
 let mut model="Unknown".to_string();let mut product="Unknown".to_string();
 for part in p.iter().skip(2){if let Some(v)=part.strip_prefix("model:"){model=v.into();}if let Some(v)=part.strip_prefix("product:"){product=v.into();}}
 list.push(Device{serial:p[0].into(),state:p[1].into(),model,product});}Ok(list)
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
fn app_action(serial:String,package:String,action:String)->Result<String,String>{
 if !valid_package(&package){return Err("Invalid package identifier.".into());}
 match action.as_str(){
  "launch"=>adb(&["shell","monkey","-p",&package,"-c","android.intent.category.LAUNCHER","1"],Some(&serial)),
  "stop"=>adb(&["shell","am","force-stop",&package],Some(&serial)),
  "info"=>adb(&["shell","dumpsys","package",&package],Some(&serial)),
  "permissions"=>adb(&["shell","dumpsys","package",&package],Some(&serial)).map(|s|s.lines().filter(|l|l.contains("permission")||l.contains("Permission")||l.contains("granted=")).collect::<Vec<_>>().join("\n")),
  "clear"=>adb(&["shell","pm","clear",&package],Some(&serial)),
  _=>Err("Unsupported application action.".into())
 }
}
#[tauri::command]
fn install_apk(serial:String,path:String)->Result<String,String>{
 let p=std::path::Path::new(&path);
 if !p.is_file() || p.extension().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase()!="apk"{return Err("Choose an existing .apk file using its full local path.".into());}
 adb(&["install","-r",&path],Some(&serial))
}
#[tauri::command]
fn device_action(serial:String,action:String)->Result<String,String>{
 match action.as_str(){
  "reboot"=>adb(&["reboot"],Some(&serial)),
  "reboot-recovery"=>adb(&["reboot","recovery"],Some(&serial)),
  "screenshot"=>{let out=Command::new(adb_binary()).args(["-s",&serial,"exec-out","screencap","-p"]).output().map_err(|e|format!("Cannot capture screenshot: {e}"))?;if !out.status.success(){return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());}let path=std::env::temp_dir().join(format!("redline-{}-screenshot.png",serial.replace(|c:char|!c.is_ascii_alphanumeric(),"_")));std::fs::write(&path,out.stdout).map_err(|e|format!("Cannot save screenshot: {e}"))?;Ok(format!("Screenshot saved to: {}",path.display()))},
  "battery"=>adb(&["shell","dumpsys","battery"],Some(&serial)),
  "processes"=>adb(&["shell","ps","-A"],Some(&serial)),
  "activities"=>adb(&["shell","dumpsys","activity","activities"],Some(&serial)),
  "packages"=>adb(&["shell","cmd","package","list","packages","-f"],Some(&serial)),
  _=>Err("Unsupported device action.".into())
 }
}
#[tauri::command]
fn capture_logcat(serial:String,lines:u32)->Result<String,String>{let n=lines.clamp(100,10000).to_string();adb(&["logcat","-d","-t",&n],Some(&serial))}
#[tauri::command]
fn diagnostic(serial:String,command:String)->Result<String,String>{
 let c=command.trim();
 let allowed=["getprop","df -h","df -h /data","free","uptime","date","id","whoami","wm size","wm density","dumpsys battery","dumpsys meminfo","pm list packages","pm list packages -3","pm list packages -s","pm list permissions","cat /proc/meminfo","cat /proc/cpuinfo","ps -A","ip addr","ip route","settings list system","settings list secure","settings list global","dumpsys activity","dumpsys window","dumpsys connectivity","dumpsys wifi","dumpsys package","cmd package list packages -f","cmd package list features","cmd overlay list","service list","getprop ro.build.fingerprint","getprop ro.product.cpu.abi","getprop ro.hardware","getprop ro.bootloader","getprop ro.build.version.security_patch","getprop persist.sys.locale","getprop ro.sf.lcd_density","getprop ro.product.brand","getprop ro.product.device","getprop ro.product.board","getprop ro.product.cpu.abilist","getprop ro.build.version.release_or_codename","getprop ro.build.version.incremental","getprop ro.build.version.sdk","getprop ro.build.version.security_patch","getprop ro.boot.verifiedbootstate","getprop ro.boot.flash.locked","wm size","wm density","dumpsys power","dumpsys thermalservice","dumpsys diskstats","dumpsys sensorservice","dumpsys usb","dumpsys input","dumpsys notification","dumpsys jobscheduler","dumpsys alarm","cmd package list libraries","dumpsys display","dumpsys graphicsstats","dumpsys batterystats","dumpsys deviceidle","dumpsys appops","dumpsys permission","dumpsys media.camera","dumpsys audio","dumpsys bluetooth_manager","dumpsys location","dumpsys accessibility","dumpsys clipboard"];
 if !allowed.contains(&c){return Err("This command is not in the built-in read-only catalog. Use the curated command list.".into());}
 let parts:Vec<&str>=c.split_whitespace().collect();let mut args=vec!["shell"];args.extend(parts);adb(&args,Some(&serial))
}
#[cfg_attr(mobile,tauri::mobile_entry_point)]
pub fn run(){tauri::Builder::default().invoke_handler(tauri::generate_handler![list_devices,device_overview,list_packages,app_action,install_apk,device_action,capture_logcat,diagnostic]).run(tauri::generate_context!()).expect("error while running REDLINE ADB");}
