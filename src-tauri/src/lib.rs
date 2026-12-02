use serde::Serialize;
use std::{fs, path::Path};
use encoding_rs::GB18030;

#[derive(Serialize)]
struct ReadResult { content: String, encoding: String }

#[tauri::command]
fn read_text_file(path: String) -> Result<ReadResult, String> {
    let data = fs::read(&path).map_err(|e| format!("无法读取文件：{e}"))?;
    let (content, encoding) = if data.starts_with(&[0xEF, 0xBB, 0xBF]) {
        (String::from_utf8(data[3..].to_vec()).map_err(|e| format!("UTF-8 BOM 文件解码失败：{e}"))?, "UTF-8 BOM")
    } else if data.starts_with(&[0xFF, 0xFE]) {
        let bytes = &data[2..];
        if bytes.len() % 2 != 0 { return Err("UTF-16 LE 文件字节数不完整，已停止读取以防乱码".into()); }
        let units: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        (String::from_utf16(&units).map_err(|e| format!("UTF-16 LE 文件解码失败：{e}"))?, "UTF-16 LE")
    } else if data.starts_with(&[0xFE, 0xFF]) {
        let bytes = &data[2..];
        if bytes.len() % 2 != 0 { return Err("UTF-16 BE 文件字节数不完整，已停止读取以防乱码".into()); }
        let units: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        (String::from_utf16(&units).map_err(|e| format!("UTF-16 BE 文件解码失败：{e}"))?, "UTF-16 BE")
    } else if let Ok(s) = String::from_utf8(data.clone()) {
        (s, "UTF-8")
    } else {
        let (decoded, _, had_errors) = GB18030.decode(&data);
        if had_errors { return Err("文件不是有效 UTF-8/GB18030 文本，已停止读取以避免保存乱码".into()); }
        (decoded.into_owned(), "GB18030")
    };
    Ok(ReadResult { content, encoding: encoding.into() })
}

#[tauri::command]
fn write_text_file(path: String, content: String, encoding: Option<String>) -> Result<(), String> {
    let p = Path::new(&path);
    if p.extension().and_then(|x| x.to_str()).map(|x| x.eq_ignore_ascii_case("txt")) != Some(true) {
        return Err("仅允许保存为 .txt 文件".into());
    }
    let format = encoding.as_deref().unwrap_or("UTF-8");
    let bytes: Vec<u8> = match format {
        "UTF-8 BOM" => [vec![0xEF, 0xBB, 0xBF], content.as_bytes().to_vec()].concat(),
        "UTF-16 LE" => [vec![0xFF, 0xFE], content.encode_utf16().flat_map(u16::to_le_bytes).collect()].concat(),
        "UTF-16 BE" => [vec![0xFE, 0xFF], content.encode_utf16().flat_map(u16::to_be_bytes).collect()].concat(),
        "GB18030" => {
            let (encoded, _, had_errors) = GB18030.encode(&content);
            if had_errors { return Err("当前内容包含无法用 GB18030 表示的字符，请改存为 UTF-8".into()); }
            encoded.into_owned()
        },
        _ => content.into_bytes(),
    };
    fs::write(p, bytes).map_err(|e| format!("写入失败：{e}"))
}

#[tauri::command]
fn list_text_files(path: String) -> Result<Vec<String>, String> {
    let it = fs::read_dir(path).map_err(|e| e.to_string())?;
    let mut v = Vec::new();
    for e in it {
        let p = e.map_err(|e| e.to_string())?.path();
        if p.is_file() && p.extension().and_then(|x| x.to_str()).map(|x| matches!(x.to_ascii_lowercase().as_str(), "txt"|"text"|"log"|"csv")) == Some(true) {
            if let Some(s) = p.to_str() { v.push(s.to_string()); }
        }
    }
    v.sort();
    Ok(v)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![read_text_file, write_text_file, list_text_files])
        .run(tauri::generate_context!())
        .expect("启动简文本失败");
}