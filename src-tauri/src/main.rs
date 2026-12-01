#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use serde::Serialize;
use std::{fs, path::Path};
#[derive(Serialize)] struct ReadResult { content:String, encoding:String }
#[tauri::command]
fn read_text_file(path:String)->Result<ReadResult,String>{
 let data=fs::read(&path).map_err(|e|format!("无法读取文件：{e}"))?;
 let (content,encoding)=if data.starts_with(&[0xEF,0xBB,0xBF]){(String::from_utf8_lossy(&data[3..]).into_owned(),"UTF-8 BOM")}
 else if data.starts_with(&[0xFF,0xFE]){let u:Vec<u16>=data[2..].chunks_exact(2).map(|c|u16::from_le_bytes([c[0],c[1]])).collect();(String::from_utf16_lossy(&u),"UTF-16 LE")}
 else if data.starts_with(&[0xFE,0xFF]){let u:Vec<u16>=data[2..].chunks_exact(2).map(|c|u16::from_be_bytes([c[0],c[1]])).collect();(String::from_utf16_lossy(&u),"UTF-16 BE")}
 else{match String::from_utf8(data.clone()){Ok(s)=>(s,"UTF-8"),Err(_)=>(String::from_utf8_lossy(&data).into_owned(),"未知编码（UTF-8 容错）")}};
 Ok(ReadResult{content,encoding:encoding.into()})
}
#[tauri::command]
fn write_text_file(path:String,content:String)->Result<(),String>{let p=Path::new(&path);if p.extension().and_then(|x|x.to_str()).map(|x|x.eq_ignore_ascii_case("txt"))!=Some(true){return Err("仅允许保存为 .txt 文件".into())}fs::write(p,content.as_bytes()).map_err(|e|format!("写入失败：{e}"))}
#[tauri::command]
fn list_text_files(path:String)->Result<Vec<String>,String>{let it=fs::read_dir(path).map_err(|e|e.to_string())?;let mut v=Vec::new();for e in it{let p=e.map_err(|e|e.to_string())?.path();if p.is_file()&&p.extension().and_then(|x|x.to_str()).map(|x|matches!(x.to_ascii_lowercase().as_str(),"txt"|"text"|"log"|"csv"))==Some(true){if let Some(s)=p.to_str(){v.push(s.to_string())}}}v.sort();Ok(v)}
#[cfg_attr(mobile,tauri::mobile_entry_point)] pub fn run(){tauri::Builder::default().plugin(tauri_plugin_dialog::init()).invoke_handler(tauri::generate_handler![read_text_file,write_text_file,list_text_files]).run(tauri::generate_context!()).expect("启动简文本失败");}
fn main(){jiantext_lib::run();}