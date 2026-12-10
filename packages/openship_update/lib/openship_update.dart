/// 給用 OpenShip 開發者簽名發佈的 iOS App 用：簽名快到期或有新版時提醒使用者，
/// 按一下就更新。Android、App Store 版和模擬器上什麼都不做。
library;

export 'src/banner.dart' show OpenShipUpdateBanner, OpenShipUpdateBuilder;
export 'src/check.dart' show OpenShipUpdate;
export 'src/status.dart' show OpenShipUpdateKind, OpenShipUpdateStatus;
