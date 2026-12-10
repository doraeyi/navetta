// 放進畫面就會自己檢查、需要時顯示的更新提示。

import 'package:flutter/material.dart';

import 'check.dart';
import 'status.dart';

/// 自己決定提示長相時用：[install] 會打開安裝連結，[dismiss] 先收起來。
typedef OpenShipUpdateBuilder = Widget Function(
  BuildContext context,
  OpenShipUpdateStatus status,
  VoidCallback install,
  VoidCallback dismiss,
);

/// 打開 App 和從背景回來時檢查一次，有更新才顯示，沒事時不佔空間。
///
/// ```dart
/// OpenShipUpdateBanner(pageUrl: 'https://you.github.io/app/')
/// ```
class OpenShipUpdateBanner extends StatefulWidget {
  const OpenShipUpdateBanner({
    super.key,
    required this.pageUrl,
    this.onStatus,
    this.builder,
    this.checker,
    this.minInterval = const Duration(minutes: 30),
  });

  /// OpenShip 產生的下載頁網址
  final String pageUrl;

  /// 每次檢查完都會呼叫，例如用來排「簽名明天到期」的本機通知（見 [OpenShipUpdateStatus.remindAt]）。
  final ValueChanged<OpenShipUpdateStatus>? onStatus;

  /// 不想用內建的卡片時，自己畫提示。
  final OpenShipUpdateBuilder? builder;

  /// 測試用：換掉實際的檢查。
  final Future<OpenShipUpdateStatus> Function()? checker;

  /// 從背景回來時，距離上次檢查至少要隔多久。
  final Duration minInterval;

  @override
  State<OpenShipUpdateBanner> createState() => _OpenShipUpdateBannerState();
}

class _OpenShipUpdateBannerState extends State<OpenShipUpdateBanner> with WidgetsBindingObserver {
  OpenShipUpdateStatus _status = OpenShipUpdateStatus.none;
  DateTime? _checkedAt;
  bool _checking = false;
  String? _dismissed;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    _check();
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state != AppLifecycleState.resumed) return;
    final last = _checkedAt;
    if (last == null || DateTime.now().difference(last) >= widget.minInterval) _check();
  }

  Future<void> _check() async {
    if (_checking) return;
    _checking = true;
    try {
      final status = await (widget.checker?.call() ?? OpenShipUpdate.check(pageUrl: widget.pageUrl));
      _checkedAt = DateTime.now();
      widget.onStatus?.call(status);
      if (mounted) setState(() => _status = status);
    } finally {
      _checking = false;
    }
  }

  /// 同一個提示收起來後，這次開著 App 就不再出現；換成別的提示（例如又出新版）才會再出現。
  String get _key => '${_status.kind}/${_status.newVersion}';

  bool get _visible {
    if (_dismissed == _key) return false;
    if (_status.canInstall) return true;
    // 簽名站還沒重簽：剩最後一天才講，讓使用者知道為什麼可能打不開
    return _status.kind == OpenShipUpdateKind.expiring && (_status.daysLeft(DateTime.now()) ?? 9) <= 1;
  }

  @override
  Widget build(BuildContext context) {
    if (!_visible) return const SizedBox.shrink();
    void install() => OpenShipUpdate.install(_status);
    void dismiss() => setState(() => _dismissed = _key);
    final custom = widget.builder;
    if (custom != null) return custom(context, _status, install, dismiss);
    return _DefaultCard(status: _status, onInstall: install, onDismiss: dismiss);
  }
}

class _DefaultCard extends StatelessWidget {
  const _DefaultCard({required this.status, required this.onInstall, required this.onDismiss});

  final OpenShipUpdateStatus status;
  final VoidCallback onInstall;
  final VoidCallback onDismiss;

  @override
  Widget build(BuildContext context) {
    final text = _Texts.of(context);
    final scheme = Theme.of(context).colorScheme;
    final days = status.daysLeft(DateTime.now()) ?? 0;
    final (IconData icon, String title, String body) = switch (status.kind) {
      OpenShipUpdateKind.newVersion => (
          Icons.system_update_rounded,
          text.newTitle(status.newVersion ?? ''),
          text.newBody,
        ),
      OpenShipUpdateKind.renew => (Icons.verified_rounded, text.renewTitle(days), text.renewBody),
      _ => (Icons.schedule_rounded, text.expiringTitle(days), text.expiringBody),
    };
    return Material(
      color: scheme.surfaceContainerHigh,
      elevation: 3,
      shadowColor: Colors.black26,
      borderRadius: BorderRadius.circular(16),
      child: Padding(
        padding: const EdgeInsets.fromLTRB(16, 12, 4, 12),
        child: Row(
          children: [
            Icon(icon, color: scheme.primary),
            const SizedBox(width: 12),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(title, style: Theme.of(context).textTheme.titleSmall),
                  const SizedBox(height: 2),
                  Text(body, style: Theme.of(context).textTheme.bodySmall),
                ],
              ),
            ),
            if (status.canInstall) ...[
              const SizedBox(width: 8),
              FilledButton(onPressed: onInstall, child: Text(text.update)),
            ],
            IconButton(
              onPressed: onDismiss,
              tooltip: text.later,
              icon: const Icon(Icons.close_rounded, size: 20),
            ),
          ],
        ),
      ),
    );
  }
}

/// 內建卡片的文字：中文介面用繁體中文，其他用英文。
class _Texts {
  const _Texts(this.zh);

  final bool zh;

  static _Texts of(BuildContext context) {
    final locale = Localizations.maybeLocaleOf(context) ?? WidgetsBinding.instance.platformDispatcher.locale;
    return _Texts(locale.languageCode == 'zh');
  }

  String get update => zh ? '更新' : 'Update';
  String get later => zh ? '稍後' : 'Later';

  String newTitle(String version) => zh ? '有新版 $version' : 'Version $version is available';
  String get newBody => zh ? '按「更新」直接安裝，資料會保留。' : 'Tap Update to install it. Your data stays.';

  String renewTitle(int days) => zh
      ? (days <= 0 ? '簽名已到期' : '簽名 $days 天後到期')
      : (days <= 0 ? 'The signature has expired' : 'The signature expires in $days ${days == 1 ? 'day' : 'days'}');
  String get renewBody =>
      zh ? '按「更新」就能再用 7 天，資料會保留。' : 'Tap Update to keep using the app for 7 more days. Your data stays.';

  String expiringTitle(int days) => zh
      ? (days <= 0 ? '簽名已到期' : '簽名明天到期')
      : (days <= 0 ? 'The signature has expired' : 'The signature expires tomorrow');
  String get expiringBody => zh
      ? '開發者還沒更新簽名。到期後 App 會打不開，要等開發者更新後到下載頁重裝。'
      : "The developer hasn't renewed the signature yet. Once it expires the app won't open until you reinstall it from the download page after they do.";
}
