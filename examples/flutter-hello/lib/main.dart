import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';

import 'expiry.dart';

void main() {
  runApp(const HelloApp());
}

class HelloApp extends StatelessWidget {
  const HelloApp({super.key, this.loadExpiry = readSideloadExpiry});

  /// 測試時可以換掉，模擬側載的到期日。
  final Future<DateTime?> Function() loadExpiry;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Hello OpenShip',
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(seedColor: const Color(0xFF3B82F6)),
      ),
      home: HomePage(loadExpiry: loadExpiry),
    );
  }
}

class HomePage extends StatefulWidget {
  const HomePage({super.key, required this.loadExpiry});

  final Future<DateTime?> Function() loadExpiry;

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  int _count = 0;
  String? _expiryWarning;

  @override
  void initState() {
    super.initState();
    widget.loadExpiry().then((expiry) {
      if (!mounted) return;
      setState(() => _expiryWarning = expiryMessage(expiry, DateTime.now()));
    });
  }

  String get _platform {
    if (kIsWeb) return '網頁版（PWA）';
    return switch (defaultTargetPlatform) {
      TargetPlatform.android => 'Android',
      TargetPlatform.iOS => 'iOS',
      _ => defaultTargetPlatform.name,
    };
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Scaffold(
      appBar: AppBar(title: const Text('Hello OpenShip')),
      body: Column(
        children: [
          if (_expiryWarning != null)
            MaterialBanner(
              content: Text(_expiryWarning!),
              leading: const Icon(Icons.schedule),
              actions: [
                TextButton(
                  onPressed: () => setState(() => _expiryWarning = null),
                  child: const Text('知道了'),
                ),
              ],
            ),
          Expanded(
            child: Center(
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text('你正在使用 $_platform', style: theme.textTheme.titleMedium),
                  const SizedBox(height: 8),
                  const Text('同一份程式碼，推一次 tag 發布三個平台。'),
                  const SizedBox(height: 32),
                  Text('$_count', style: theme.textTheme.displayMedium),
                  const Text('按了幾次'),
                ],
              ),
            ),
          ),
        ],
      ),
      floatingActionButton: FloatingActionButton(
        onPressed: () => setState(() => _count++),
        tooltip: '加一',
        child: const Icon(Icons.add),
      ),
    );
  }
}
