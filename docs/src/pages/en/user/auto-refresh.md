---
layout: ../../../layouts/Doc.astro
title: Automatic refresh
---

Apps signed with a free Apple ID **expire after 7 days** and must be refreshed in SideStore. A Shortcuts automation can do it daily.

1. Shortcuts → Automation → **+**.
2. **Time of Day**, daily, at a time you don't use the phone (e.g. 3:00 AM).
3. **Run Immediately**, notifications off.
4. Action: SideStore's **Refresh All Apps**. (Names can vary by version; search for "SideStore".)

Refreshing requires SideStore's VPN app to be running and a network connection. If it fails, open SideStore → My Apps and pull to refresh.

SideStore's My Apps shows the days left. Apps built from the OpenShip template also warn you when 3 days or fewer remain, and the download page has a reminder you can reset each time you refresh.
