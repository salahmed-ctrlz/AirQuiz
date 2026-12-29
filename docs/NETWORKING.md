# Networking

AirQuiz needs one thing: your computer and the students' phones on the same local network. It needs no internet connection, account or cloud service.

## Sharing

1. Connect the computer to the network the class will use.
2. In AirQuiz, choose **Share** and pick that network. The recommended one is listed first.
3. Students scan the QR code, or type the address shown, such as `http://192.168.1.20`.

Until you share, AirQuiz can only be reached from your own computer. Stopping sharing disconnects the phones.

Networks that phones cannot reach, such as VPNs and virtual machine adapters, are not offered.

### The address

- The **numbered address** and the **QR code** always work when the network does.
- `http://airquiz.local` is easier to read out, and works on most recent phones and computers. Some Android phones and some routers do not support it. If another computer on the network already uses the name, yours becomes `airquiz-2.local`.
- AirQuiz uses port 80, so the address has no number at the end. If another program holds port 80, it uses one from 8000 to 8019 and the address ends in `:8000` or similar.
- The address can change when you reconnect to a network. Show the current one; do not print it in advance.

## Which network to use

| Network | What to expect |
|---|---|
| Your own router or access point | The most dependable choice. No internet line is needed. Connect the computer by cable if you can, which leaves the Wi-Fi to the phones. |
| School or campus Wi-Fi | Often works. Many such networks stop devices from talking to each other (see below). |
| Hotspot from your laptop | Small groups. Windows allows 8 devices. |
| Hotspot from a phone | Small groups. Many phones allow only 5 to 10 devices. |
| Mobile data, or phones on a different Wi-Fi | Does not work. |

How many students a network can take depends mostly on the access point. Inexpensive home routers can struggle with a few dozen phones. Try your setup with a class before you rely on it for an exam.

Several access points work as long as they belong to the same network.

### Client isolation

Guest, school and public networks often block traffic between devices. The sign is that your computer is fine, but no phone can open the address. AirQuiz shows how many devices have reached it since you started sharing: if that stays at zero while students try, suspect isolation or a firewall.

AirQuiz cannot get around isolation. Ask the network administrator for a network that allows it, or bring a router or use a hotspot.

## Using a hotspot

A hotspot is the computer's own network. Start it first, then choose it under **Share**.

- **Windows:** Settings, Network & internet, Mobile hotspot. Windows usually wants an internet connection to share before it will turn the hotspot on.
- **macOS:** System Settings, General, Sharing, Internet Sharing. Share a wired connection over Wi-Fi.
- **Linux:** in the network settings choose "Turn On Wi-Fi Hotspot", or run `nmcli device wifi hotspot`.

A phone may notice that the network has no internet and switch back to mobile data. Tell students to stay connected, and to turn mobile data off if the page will not load.

## Firewall

The computer's firewall must let phones in.

- **Windows, installed for everyone:** the installer allows AirQuiz on private and public networks, from the local network only. Uninstalling removes the rule.
- **Windows, installed for one user or portable:** Windows asks the first time you share. Allow access on both private and public networks. If you closed that question, open Windows Security, Firewall & network protection, "Allow an app through firewall", and tick AirQuiz for both.
- **macOS:** choose **Allow** when asked about incoming connections and local network access. You can change this later in System Settings.
- **Linux:** if you use a firewall, open TCP ports 80 and 8000 to 8019, and UDP port 5353 for `airquiz.local`. With ufw: `sudo ufw allow 80/tcp`, `sudo ufw allow 8000:8019/tcp`, `sudo ufw allow 5353/udp`.

Security software from other vendors may have its own firewall with the same settings.

## Troubleshooting

| Problem | Try |
|---|---|
| No phone can open the address | Check the phones are on the same Wi-Fi as the computer. Then check the firewall, then suspect client isolation. |
| One phone cannot open it | Turn off mobile data and any VPN on that phone. Type the full address, starting with `http://`. |
| The browser says the site is not secure | Expected. The connection is inside your local network and uses plain HTTP. |
| `airquiz.local` does not open | Use the numbered address or the QR code. |
| The Wi-Fi name is not shown | Windows 11 and recent macOS hide it unless location access is allowed. The adapter name is shown instead, and everything works the same. |
| The network you want is missing | Connect to it, wait a few seconds and look again. Disconnect any VPN if it blocks local traffic. |
| AirQuiz says the network was lost | Reconnect the computer, then share again and show the new address. |
| Phones drop during the quiz | The computer may have left the network, or the access point is full. Answers already confirmed on a phone are saved. |

## Privacy and safety

Anyone on the shared network can reach the join page, so students still need the room code. Traffic is not encrypted, so on a network you do not trust, use your own router or hotspot instead. To run AirQuiz on a server with HTTPS, use hosted mode.
