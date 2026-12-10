import 'package:flutter/material.dart';
import 'package:openship_update/openship_update.dart';

void main() => runApp(const ExampleApp());

class ExampleApp extends StatelessWidget {
  const ExampleApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      home: Scaffold(
        appBar: AppBar(title: const Text('My app')),
        body: Stack(
          children: [
            const Center(child: Text('Your app here')),
            Positioned(
              left: 16,
              right: 16,
              bottom: 24,
              child: OpenShipUpdateBanner(
                // The download page OpenShip generates for your app
                pageUrl: 'https://you.github.io/your-app/',
                onStatus: (status) => debugPrint('$status, remind at ${status.remindAt}'),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
