//! iPhone 相關指令：列出裝置、產生 SideStore 配對檔。

use std::path::PathBuf;

use anyhow::{Result, bail};
use clap::Args;
use openship_core::{pairing, usbmuxd};

pub fn devices() -> Result<()> {
    let list = usbmuxd::list_devices()?;
    if list.is_empty() {
        println!("沒有偵測到 iPhone。請用 USB 線連接並解鎖手機");
        return Ok(());
    }
    for d in list {
        let info = usbmuxd::device_info(d.device_id).unwrap_or_default();
        let trusted = matches!(usbmuxd::read_pair_record(&d.udid), Ok(Some(_)));
        println!(
            "{}  {}  {} iOS {}  {}  {}",
            d.udid,
            d.connection,
            if info.name.is_empty() {
                "（名稱未知）"
            } else {
                &info.name
            },
            if info.ios_version.is_empty() {
                "?"
            } else {
                &info.ios_version
            },
            info.product_type,
            if trusted {
                "已信任"
            } else {
                "尚未信任這部電腦"
            }
        );
    }
    Ok(())
}

#[derive(Args)]
pub struct PairArgs {
    /// 指定裝置 UDID；只接一支手機時可省略
    #[arg(long)]
    udid: Option<String>,
    /// 配對檔要存的資料夾
    #[arg(long, short, default_value = ".")]
    out: PathBuf,
}

pub fn pair(a: PairArgs) -> Result<()> {
    let list = usbmuxd::list_devices()?;
    let device = match (&a.udid, list.len()) {
        (Some(u), _) => list
            .into_iter()
            .find(|d| &d.udid == u)
            .ok_or_else(|| anyhow::anyhow!("找不到 UDID 為 {u} 的裝置"))?,
        (None, 0) => bail!("沒有偵測到 iPhone。請用 USB 線連接並解鎖手機"),
        (None, 1) => list.into_iter().next().unwrap(),
        (None, n) => bail!("接了 {n} 支手機，請用 --udid 指定（`openship devices` 可以看 UDID）"),
    };
    let Some(record) = usbmuxd::read_pair_record(&device.udid)? else {
        bail!(
            "這台電腦還沒被手機信任。請解鎖 iPhone，在「要信任這部電腦嗎？」按「信任」並輸入密碼；\
             沒看到提示的話，開一次 iTunes 或「Apple 裝置」app 再試"
        );
    };
    let file = pairing::make_pairing_file(&record, &device.udid)?;
    std::fs::create_dir_all(&a.out)?;
    let path = a.out.join(pairing::file_name(&device.udid));
    std::fs::write(&path, file)?;
    println!("已產生配對檔：{}", path.display());
    println!("這個檔案等同於這台電腦對手機的存取權限，不要上傳或分享給別人。");
    Ok(())
}
