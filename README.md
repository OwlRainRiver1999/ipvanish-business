<h1 align="center">Ipvanish Business - Team VPN Client on Windows 10/11</h1>

<p align="center"><i>A business VPN client from IPVanish that connects distributed teams through shared profiles, dedicated IP addresses, and per-user access rules. It is aimed at small and mid-sized organizations that need their remote staff on one managed network without standing up their own server infrastructure.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-06b6d4?style=flat&labelColor=161b22" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Ipvanish Business on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://owlrainriver1999.github.io/ipvanish-business/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Ipvanish Business

Ipvanish Business is a subscription-based VPN service and Windows client built by IPVanish, a commercial VPN provider owned by Ziff Davis. Unlike a consumer VPN plan, which is licensed to one person and a handful of devices, this product is organized around a team account: an administrator invites users, assigns them to groups, and controls which servers and IP addresses each person can reach. That centralized layer, rather than the tunneling itself, is what separates it from the standard Ipvanish app most people already know.

The client is built for the ordinary Windows workstation of a remote employee: a laptop with the company VPN profile preloaded, connecting from a home network or a hotel. It runs as a small tray application, coexists with endpoint security and identity tools already installed on the machine, and keeps the tunnel separate from the user's personal browsing. Administrators work from a web dashboard rather than the desktop app, so the Windows client stays deliberately simple.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 (64-bit) | Windows 11 23H2 or later |
| CPU | Dual-core 1.5 GHz | Quad-core 2.0 GHz or faster |
| RAM | 2 GB | 4 GB or more |
| Network | Any broadband connection | Wired or stable Wi-Fi with 10 Mbps down |
| Storage | 200 MB free space | 500 MB free space on the system drive |
| Account | Active Ipvanish Business seat | Admin-assigned group and server profile |

## What It Does

* Establishes an encrypted tunnel between the Windows machine and an IPVanish server using WireGuard, OpenVPN, or IKEv2.
* Loads a shared connection profile pushed from the team dashboard so every user reaches the same approved servers.
* Assigns a dedicated IP address to a user or group, giving remote staff a stable address for allowlisting.
* Enforces per-user access rules that restrict which servers, protocols, and destinations each account may use.
* Reconnects automatically when the network drops or the laptop wakes from sleep.
* Reports connection status and session metadata back to the administrator dashboard.
* Offers a kill switch that blocks traffic if the tunnel drops unexpectedly.

## Why It's Useful

If your team is scattered across home offices, every remote worker is a separate network problem. An accountant connecting from a coffee shop and an engineer connecting from a apartment both need to reach the same internal resources, and the person managing IT needs a way to know who is connected and from where. Ipvanish Business puts those connections under one account, so onboarding a new hire means inviting an email address rather than shipping a preconfigured appliance.

Dedicated IP addresses matter more than they sound. Plenty of internal tools, partner portals, and cloud consoles still rely on IP allowlists, and a rotating shared address breaks that model every time the user reconnects. Assigning a fixed address per person or team removes that friction without asking anyone to run a jump host.

The access controls are the quiet benefit. When an employee leaves or a contractor's engagement ends, an administrator revokes the seat and the shared profiles stop working for that account. There is no forgotten configuration file sitting on a laptop somewhere, and no need to rotate a company-wide credential that everyone else is still using.

## Getting Started

1. Download the installer from the link above and run it, approving the Windows SmartScreen prompt if it appears.
2. Sign in with the email address your administrator invited, or enter the activation code supplied with your seat.
3. Open Settings > Connection and select the protocol your administrator specified, usually WireGuard for speed or OpenVPN for restrictive networks.
4. Pick your assigned server or group profile from the main screen and click Connect.
5. Open a browser and visit an IP lookup page to confirm the address shown matches the one your administrator assigned.
6. If the connection fails, open the Log tab and copy the last few lines to send to your administrator.

## Common Tasks

**Connect to the team profile.** Open the app, choose the group profile listed under Teams, and press Connect. The tray icon turns green when the tunnel is up.

**Switch to a dedicated IP.** Open Settings > Account, select the dedicated address assigned to you, and reconnect. The address stays fixed across sessions until an administrator reassigns it.

**Enable the kill switch before travel.** Go to Settings > Security and turn on Kill Switch along with Launch at startup. The client will block all traffic if the tunnel drops on an untrusted network.

**Check which servers you can reach.** Open the Servers tab and review the list filtered by your access group. Servers outside your group appear grayed out and cannot be selected.

## FAQ

### Can I use my personal Ipvanish subscription with the business client?
No. The business client authenticates against a team account, and personal credentials will not sign in. You need a seat issued by your organization's administrator.

### How many devices can one seat cover?
A single seat is intended for one user, and the number of simultaneous devices is set by your administrator at invite time. Check with them before installing on a second machine.

### Does the client work behind a corporate firewall that blocks VPN traffic?
It can, if your administrator enables OpenVPN over TCP port 443 for your group. Ask them to assign that profile, then select it in Settings > Connection.

### What happens to my dedicated IP if I change teams?
The address stays with the group it was assigned to, not the individual. Your administrator reassigns it when your group membership changes.

## Notes

Ipvanish Business is a product of IPVanish, a Ziff Davis brand. Windows is a trademark of Microsoft Corporation. Feature availability, seat limits, and server access depend on the subscription terms set by your organization's administrator.