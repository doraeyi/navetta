import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:openship_update/openship_update.dart';

void main() {
  Widget app(OpenShipUpdateStatus status, {ValueChanged<OpenShipUpdateStatus>? onStatus}) => MaterialApp(
        locale: const Locale('zh'),
        supportedLocales: const [Locale('zh'), Locale('en')],
        localizationsDelegates: GlobalMaterialLocalizations.delegates,
        home: Scaffold(
          body: OpenShipUpdateBanner(
            pageUrl: 'https://example.dev/app/',
            checker: () async => status,
            onStatus: onStatus,
          ),
        ),
      );

  testWidgets('沒事時不顯示', (tester) async {
    OpenShipUpdateStatus? got;
    await tester.pumpWidget(app(OpenShipUpdateStatus.none, onStatus: (s) => got = s));
    await tester.pump();
    expect(find.byType(FilledButton), findsNothing);
    expect(got?.kind, OpenShipUpdateKind.none);
  });

  testWidgets('有新版時顯示更新按鈕，按叉叉收起來', (tester) async {
    await tester.pumpWidget(app(OpenShipUpdateStatus(
      kind: OpenShipUpdateKind.newVersion,
      newVersion: '0.2.7',
      expiresAt: DateTime.now().add(const Duration(days: 5)),
      installUrl: 'itms-services://x',
    )));
    await tester.pump();
    expect(find.text('有新版 0.2.7'), findsOneWidget);
    expect(find.widgetWithText(FilledButton, '更新'), findsOneWidget);

    await tester.tap(find.byTooltip('稍後'));
    await tester.pump();
    expect(find.text('有新版 0.2.7'), findsNothing);
  });

  testWidgets('簽名站還沒重簽時，最後一天才提醒，而且沒有更新按鈕', (tester) async {
    await tester.pumpWidget(app(OpenShipUpdateStatus(
      kind: OpenShipUpdateKind.expiring,
      expiresAt: DateTime.now().add(const Duration(hours: 20)),
      installUrl: 'itms-services://x',
    )));
    await tester.pump();
    expect(find.text('簽名明天到期'), findsOneWidget);
    expect(find.byType(FilledButton), findsNothing);
  });
}
