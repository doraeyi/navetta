//! SideStore 的配對檔（pairing file）。
//!
//! iPhone 按下「信任這部電腦」後，usbmuxd 會保存一份配對紀錄（pair record）。
//! SideStore 要的配對檔就是這份紀錄再加上裝置的 `UDID`，用 XML plist 存成
//! `<UDID>.mobiledevicepairing`。這個模組只做格式轉換，不碰網路也不碰帳密。

use plist::{Dictionary, Value};

use crate::Error;

/// 配對紀錄裡一定要有的欄位，少一個 SideStore 就連不上裝置。
pub const REQUIRED_KEYS: [&str; 6] = [
    "HostID",
    "SystemBUID",
    "HostCertificate",
    "HostPrivateKey",
    "DeviceCertificate",
    "RootCertificate",
];

pub fn file_name(udid: &str) -> String {
    format!("{udid}.mobiledevicepairing")
}

/// 把 usbmuxd 給的配對紀錄（binary 或 XML plist）轉成 SideStore 的配對檔（XML plist）。
pub fn make_pairing_file(pair_record: &[u8], udid: &str) -> Result<Vec<u8>, Error> {
    if udid.trim().is_empty() {
        return Err(Error::Pairing("UDID 是空的".into()));
    }
    let value = Value::from_reader(std::io::Cursor::new(pair_record))
        .map_err(|e| Error::Pairing(format!("配對紀錄讀不懂：{e}")))?;
    let mut dict: Dictionary = value
        .into_dictionary()
        .ok_or_else(|| Error::Pairing("配對紀錄不是 dictionary".into()))?;

    let missing: Vec<&str> = REQUIRED_KEYS
        .iter()
        .copied()
        .filter(|k| !dict.contains_key(k))
        .collect();
    if !missing.is_empty() {
        return Err(Error::Pairing(format!(
            "配對紀錄缺少 {}，請在 iPhone 上重新按一次「信任」",
            missing.join("、")
        )));
    }
    dict.insert("UDID".into(), Value::String(udid.to_string()));

    let mut out = Vec::new();
    Value::Dictionary(dict)
        .to_writer_xml(&mut out)
        .map_err(|e| Error::Pairing(e.to_string()))?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn fake_record() -> Vec<u8> {
        let mut d = Dictionary::new();
        for k in REQUIRED_KEYS {
            d.insert(k.into(), Value::Data(k.as_bytes().to_vec()));
        }
        d.insert("WiFiMACAddress".into(), Value::String("aa:bb".into()));
        let mut out = Vec::new();
        Value::Dictionary(d).to_writer_binary(&mut out).unwrap();
        out
    }

    #[test]
    fn adds_udid_and_writes_xml() {
        let out = make_pairing_file(&fake_record(), "00008110-ABC").unwrap();
        let text = String::from_utf8(out.clone()).unwrap();
        assert!(text.starts_with("<?xml"));
        let v = Value::from_reader_xml(out.as_slice()).unwrap();
        let d = v.as_dictionary().unwrap();
        assert_eq!(d["UDID"].as_string(), Some("00008110-ABC"));
        assert_eq!(d["WiFiMACAddress"].as_string(), Some("aa:bb"));
        assert_eq!(d["HostID"].as_data(), Some(&b"HostID"[..]));
        assert_eq!(file_name("X"), "X.mobiledevicepairing");
    }

    #[test]
    fn rejects_incomplete_records() {
        let mut d = Dictionary::new();
        d.insert("HostID".into(), Value::String("x".into()));
        let mut buf = Vec::new();
        Value::Dictionary(d).to_writer_xml(&mut buf).unwrap();
        let err = make_pairing_file(&buf, "U").unwrap_err().to_string();
        assert!(err.contains("SystemBUID"), "{err}");
        assert!(make_pairing_file(b"garbage", "U").is_err());
        assert!(make_pairing_file(&fake_record(), " ").is_err());
    }
}
