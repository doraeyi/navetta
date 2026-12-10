## 0.1.0

- First release.
- `OpenShipUpdateBanner`: checks when the app opens and resumes, shows a card when a new version or a renewed signature is ready, and opens the iOS install prompt with one tap.
- `OpenShipUpdate.check()` and `OpenShipUpdate.install()` for custom UI.
- `OpenShipUpdateStatus.remindAt` for scheduling a local notification the day before the signature expires.
