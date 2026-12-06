import 'package:flutter/material.dart';
import 'package:flutter_hello/main.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  testWidgets('按鈕會加一', (tester) async {
    await tester.pumpWidget(HelloApp(loadExpiry: () async => null));
    await tester.pump();
    expect(find.text('0'), findsOneWidget);
    await tester.tap(find.byIcon(Icons.add));
    await tester.pump();
    expect(find.text('1'), findsOneWidget);
    expect(find.byType(MaterialBanner), findsNothing);
  });

  testWidgets('簽名快到期時顯示提醒，可以關掉', (tester) async {
    final soon = DateTime.now().add(const Duration(days: 1, hours: 2));
    await tester.pumpWidget(HelloApp(loadExpiry: () async => soon));
    await tester.pump();
    expect(find.textContaining('還剩 1 天'), findsOneWidget);
    await tester.tap(find.text('知道了'));
    await tester.pump();
    expect(find.byType(MaterialBanner), findsNothing);
  });
}
