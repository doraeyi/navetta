## 0.1.0

- First release under the new name. This package was published as `openship_update` before the project was renamed from OpenShip to Navetta; the API is the same with `OpenShip` replaced by `Navetta`.
- `NavettaUpdateBanner`: checks when the app opens and resumes, shows a card when a new version or a renewed signature is ready, and opens the iOS install prompt with one tap.
- `NavettaUpdate.check()` and `NavettaUpdate.install()` for custom UI.
- `NavettaUpdateStatus.remindAt` for scheduling a local notification the day before the signature expires.
