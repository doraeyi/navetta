//! 最小的 usbmuxd 用戶端：列出 USB 連接的 iPhone、讀配對紀錄、問裝置名稱。
//!
//! Windows 上 usbmuxd 由 Apple Mobile Device Service 提供（裝 iTunes 或 Apple 裝置 app 時一起裝），
//! 聽在 127.0.0.1:27015；Linux／macOS 是 `/var/run/usbmuxd`。
//! 可以用環境變數 `USBMUXD_SOCKET_ADDRESS`（`host:port`）覆寫。

use std::io::{Read, Write};
use std::time::Duration;

use plist::{Dictionary, Value};

use crate::Error;

const PLIST_MESSAGE: u32 = 8;
const LOCKDOWN_PORT: u16 = 62078;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Device {
    pub device_id: u64,
    pub udid: String,
    /// `USB` 或 `Network`。
    pub connection: String,
}

pub trait Stream: Read + Write + Send {}
impl<T: Read + Write + Send> Stream for T {}

/// 開一條到 usbmuxd 的連線。
pub fn connect() -> Result<Box<dyn Stream>, Error> {
    let unavailable = |e: std::io::Error| {
        Error::Device(format!(
            "連不到 Apple 裝置服務（usbmuxd）：{e}。Windows 請先安裝 iTunes 或 Microsoft Store 的「Apple 裝置」app"
        ))
    };
    if let Ok(addr) = std::env::var("USBMUXD_SOCKET_ADDRESS") {
        let s =
            std::net::TcpStream::connect(addr.trim_start_matches("UNIX:")).map_err(unavailable)?;
        s.set_read_timeout(Some(Duration::from_secs(10))).ok();
        return Ok(Box::new(s));
    }
    #[cfg(unix)]
    {
        let s = std::os::unix::net::UnixStream::connect("/var/run/usbmuxd").map_err(unavailable)?;
        s.set_read_timeout(Some(Duration::from_secs(10))).ok();
        Ok(Box::new(s))
    }
    #[cfg(not(unix))]
    {
        let addr: std::net::SocketAddr = "127.0.0.1:27015".parse().unwrap();
        let s = std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(3))
            .map_err(unavailable)?;
        s.set_read_timeout(Some(Duration::from_secs(10))).ok();
        Ok(Box::new(s))
    }
}

fn request(kind: &str) -> Dictionary {
    let mut d = Dictionary::new();
    d.insert("MessageType".into(), Value::String(kind.into()));
    d.insert(
        "ClientVersionString".into(),
        Value::String("openship".into()),
    );
    d.insert("ProgName".into(), Value::String("openship".into()));
    d.insert("kLibUSBMuxVersion".into(), Value::Integer(3.into()));
    d
}

/// 送一個 usbmuxd 封包：16 bytes 標頭（長度、版本 1、訊息 8、tag），後面是 XML plist。
pub fn send(stream: &mut dyn Stream, tag: u32, body: Dictionary) -> Result<(), Error> {
    let mut xml = Vec::new();
    Value::Dictionary(body)
        .to_writer_xml(&mut xml)
        .map_err(|e| Error::Device(e.to_string()))?;
    let mut packet = Vec::with_capacity(16 + xml.len());
    packet.extend_from_slice(&((16 + xml.len()) as u32).to_le_bytes());
    packet.extend_from_slice(&1u32.to_le_bytes());
    packet.extend_from_slice(&PLIST_MESSAGE.to_le_bytes());
    packet.extend_from_slice(&tag.to_le_bytes());
    packet.extend_from_slice(&xml);
    stream.write_all(&packet)?;
    stream.flush()?;
    Ok(())
}

pub fn receive(stream: &mut dyn Stream) -> Result<Dictionary, Error> {
    let mut header = [0u8; 16];
    stream.read_exact(&mut header)?;
    let len = u32::from_le_bytes(header[0..4].try_into().unwrap()) as usize;
    if !(16..=16 * 1024 * 1024).contains(&len) {
        return Err(Error::Device(format!("usbmuxd 回傳的長度不合理：{len}")));
    }
    let mut body = vec![0u8; len - 16];
    stream.read_exact(&mut body)?;
    Value::from_reader(std::io::Cursor::new(body))
        .map_err(|e| Error::Device(format!("usbmuxd 回應讀不懂：{e}")))?
        .into_dictionary()
        .ok_or_else(|| Error::Device("usbmuxd 回應不是 dictionary".into()))
}

fn result_error(reply: &Dictionary, what: &str) -> Option<Error> {
    let n = reply.get("Number")?.as_unsigned_integer()?;
    if n == 0 {
        return None;
    }
    let reason = match n {
        2 => "找不到裝置，可能已經拔掉了",
        3 => "裝置拒絕連線",
        6 => "參數錯誤",
        _ => "未知錯誤",
    };
    Some(Error::Device(format!("{what}失敗（{n}）：{reason}")))
}

pub fn parse_device_list(reply: &Dictionary) -> Vec<Device> {
    let mut out = Vec::new();
    let Some(list) = reply.get("DeviceList").and_then(Value::as_array) else {
        return out;
    };
    for item in list {
        let Some(props) = item
            .as_dictionary()
            .and_then(|d| d.get("Properties"))
            .and_then(Value::as_dictionary)
        else {
            continue;
        };
        let (Some(id), Some(udid)) = (
            props.get("DeviceID").and_then(Value::as_unsigned_integer),
            props.get("SerialNumber").and_then(Value::as_string),
        ) else {
            continue;
        };
        out.push(Device {
            device_id: id,
            udid: udid.to_string(),
            connection: props
                .get("ConnectionType")
                .and_then(Value::as_string)
                .unwrap_or("USB")
                .to_string(),
        });
    }
    // 同一支手機可能同時以 USB 與 Wi‑Fi 出現，只留 USB 那筆。
    out.sort_by_key(|d| (d.udid.clone(), d.connection != "USB"));
    out.dedup_by(|a, b| a.udid == b.udid);
    out
}

pub fn list_devices() -> Result<Vec<Device>, Error> {
    let mut s = connect()?;
    send(s.as_mut(), 1, request("ListDevices"))?;
    Ok(parse_device_list(&receive(s.as_mut())?))
}

/// 讀配對紀錄。回傳 `Ok(None)` 代表這台電腦還沒被手機信任。
pub fn read_pair_record(udid: &str) -> Result<Option<Vec<u8>>, Error> {
    let mut s = connect()?;
    let mut req = request("ReadPairRecord");
    req.insert("PairRecordID".into(), Value::String(udid.into()));
    send(s.as_mut(), 2, req)?;
    let reply = receive(s.as_mut())?;
    if let Some(data) = reply.get("PairRecordData").and_then(Value::as_data) {
        return Ok(Some(data.to_vec()));
    }
    Ok(None)
}

/// 透過 lockdown 讀裝置資訊（名稱、型號、iOS 版本）。這幾個值不需要配對就讀得到；
/// 讀不到就回空字串，不影響後續流程。
pub fn device_info(device_id: u64) -> Result<DeviceInfo, Error> {
    let mut s = connect()?;
    let mut req = request("Connect");
    req.insert("DeviceID".into(), Value::Integer(device_id.into()));
    // usbmuxd 要的 port 是網路位元組順序。
    req.insert(
        "PortNumber".into(),
        Value::Integer((LOCKDOWN_PORT.swap_bytes() as u64).into()),
    );
    send(s.as_mut(), 3, req)?;
    let reply = receive(s.as_mut())?;
    if let Some(e) = result_error(&reply, "連到裝置") {
        return Err(e);
    }
    let mut get = |key: &str| -> Result<String, Error> {
        let mut d = Dictionary::new();
        d.insert("Label".into(), Value::String("openship".into()));
        d.insert("Request".into(), Value::String("GetValue".into()));
        d.insert("Key".into(), Value::String(key.into()));
        lockdown_send(s.as_mut(), d)?;
        let r = lockdown_receive(s.as_mut())?;
        Ok(r.get("Value")
            .and_then(Value::as_string)
            .unwrap_or_default()
            .to_string())
    };
    Ok(DeviceInfo {
        name: get("DeviceName").unwrap_or_default(),
        product_type: get("ProductType").unwrap_or_default(),
        ios_version: get("ProductVersion").unwrap_or_default(),
    })
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct DeviceInfo {
    pub name: String,
    pub product_type: String,
    pub ios_version: String,
}

/// lockdown 的封包：4 bytes 大端序長度 + XML plist。
fn lockdown_send(stream: &mut dyn Stream, body: Dictionary) -> Result<(), Error> {
    let mut xml = Vec::new();
    Value::Dictionary(body)
        .to_writer_xml(&mut xml)
        .map_err(|e| Error::Device(e.to_string()))?;
    stream.write_all(&(xml.len() as u32).to_be_bytes())?;
    stream.write_all(&xml)?;
    stream.flush()?;
    Ok(())
}

fn lockdown_receive(stream: &mut dyn Stream) -> Result<Dictionary, Error> {
    let mut len = [0u8; 4];
    stream.read_exact(&mut len)?;
    let len = u32::from_be_bytes(len) as usize;
    if len > 4 * 1024 * 1024 {
        return Err(Error::Device("lockdown 回應太大".into()));
    }
    let mut body = vec![0u8; len];
    stream.read_exact(&mut body)?;
    Value::from_reader(std::io::Cursor::new(body))
        .map_err(|e| Error::Device(e.to_string()))?
        .into_dictionary()
        .ok_or_else(|| Error::Device("lockdown 回應不是 dictionary".into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// 讀寫分開的假連線：寫進去的存起來，讀的從預先準備好的資料拿。
    struct Fake {
        input: Cursor<Vec<u8>>,
        output: Vec<u8>,
    }
    impl Read for Fake {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            self.input.read(b)
        }
    }
    impl Write for Fake {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.output.extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn device(id: u64, udid: &str, conn: &str) -> Value {
        let mut p = Dictionary::new();
        p.insert("DeviceID".into(), Value::Integer(id.into()));
        p.insert("SerialNumber".into(), Value::String(udid.into()));
        p.insert("ConnectionType".into(), Value::String(conn.into()));
        let mut d = Dictionary::new();
        d.insert("Properties".into(), Value::Dictionary(p));
        Value::Dictionary(d)
    }

    #[test]
    fn packet_round_trip() {
        let mut f = Fake {
            input: Cursor::new(Vec::new()),
            output: Vec::new(),
        };
        send(&mut f, 7, request("ListDevices")).unwrap();
        let len = u32::from_le_bytes(f.output[0..4].try_into().unwrap()) as usize;
        assert_eq!(len, f.output.len());
        assert_eq!(u32::from_le_bytes(f.output[8..12].try_into().unwrap()), 8);
        assert_eq!(u32::from_le_bytes(f.output[12..16].try_into().unwrap()), 7);

        let mut back = Fake {
            input: Cursor::new(f.output),
            output: Vec::new(),
        };
        let d = receive(&mut back).unwrap();
        assert_eq!(d["MessageType"].as_string(), Some("ListDevices"));
    }

    #[test]
    fn device_list_prefers_usb_and_skips_junk() {
        let mut reply = Dictionary::new();
        reply.insert(
            "DeviceList".into(),
            Value::Array(vec![
                device(2, "AAA", "Network"),
                device(1, "AAA", "USB"),
                device(3, "BBB", "USB"),
                Value::String("junk".into()),
            ]),
        );
        let list = parse_device_list(&reply);
        assert_eq!(list.len(), 2);
        assert_eq!(
            list[0],
            Device {
                device_id: 1,
                udid: "AAA".into(),
                connection: "USB".into()
            }
        );
        assert_eq!(list[1].udid, "BBB");
        assert!(parse_device_list(&Dictionary::new()).is_empty());
    }

    #[test]
    fn result_numbers() {
        let mut d = Dictionary::new();
        d.insert("Number".into(), Value::Integer(0.into()));
        assert!(result_error(&d, "x").is_none());
        d.insert("Number".into(), Value::Integer(3.into()));
        assert!(
            result_error(&d, "連到裝置")
                .unwrap()
                .to_string()
                .contains("拒絕")
        );
    }

    #[test]
    fn rejects_bad_lengths() {
        let mut f = Fake {
            input: Cursor::new(vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            output: vec![],
        };
        assert!(receive(&mut f).is_err());
    }

    #[test]
    fn lockdown_framing() {
        let mut f = Fake {
            input: Cursor::new(Vec::new()),
            output: Vec::new(),
        };
        let mut d = Dictionary::new();
        d.insert("Value".into(), Value::String("Liam 的 iPhone".into()));
        lockdown_send(&mut f, d).unwrap();
        let mut back = Fake {
            input: Cursor::new(f.output),
            output: Vec::new(),
        };
        assert_eq!(
            lockdown_receive(&mut back).unwrap()["Value"].as_string(),
            Some("Liam 的 iPhone")
        );
    }
}
