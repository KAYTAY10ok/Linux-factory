// Linux Factory — one module of the Quickshell bar. In a vertical bar the
// modules stack: an icon over its value, the clock on two lines, the window
// title turned on its side.
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Hyprland
import Quickshell.Wayland
import Quickshell.Widgets
import Quickshell.Services.Mpris
import Quickshell.Services.Pipewire
import Quickshell.Services.SystemTray
import Quickshell.Services.UPower

Item {
    id: root
    property string name
    property bool pill: false
    property bool vertical: false
    property int barHeight: 28
    // A Nerd Font icon from its code point.
    function g(cp) { return String.fromCodePoint(cp); }
    readonly property int pad: pill ? (vertical ? 10 : 22) : (vertical ? 4 : 8)
    implicitWidth: vertical ? barHeight - 8 : (loader.item ? loader.item.implicitWidth + pad : 0)
    implicitHeight: vertical ? (loader.item ? loader.item.implicitHeight + pad : 0) : barHeight - 6
    // A module hides itself with `shown` (its own `visible` would follow this item's).
    visible: loader.item !== null && loader.item.shown !== false

    Rectangle {
        anchors.fill: parent
        visible: root.pill
        radius: Math.min(Theme.rounding, (root.vertical ? width : height) / 2)
        color: Qt.rgba(Theme.surface.r, Theme.surface.g, Theme.surface.b, 0.85)
    }

    Loader {
        id: loader
        anchors.centerIn: parent
        sourceComponent: {
            switch (root.name) {
            case "launcher": return launcherC;
            case "workspaces": return workspacesC;
            case "window-title": return titleC;
            case "media": return mediaC;
            case "clock": return clockC;
            case "date": return dateC;
            case "weather": return weatherC;
            case "cpu": return cpuC;
            case "memory": return memC;
            case "temperature": return tempC;
            case "disk": return diskC;
            case "network": return netC;
            case "bluetooth": return btC;
            case "volume": return volumeC;
            case "battery": return batteryC;
            case "tray": return trayC;
            case "notifications": return notifC;
            case "power": return powerC;
            default: return null;
            }
        }
    }

    component Label: Text {
        color: Theme.fg
        font.family: Theme.font
        font.pixelSize: Theme.fontSize + 1
    }

    // An icon and its value: side by side, or the icon over the value.
    // Clickable ones set `clickable` and handle `activated`.
    component Stat: Item {
        id: stat
        property string icon
        property string value
        property color iconColor: Theme.accent2
        property bool showValue: true
        property bool clickable: false
        signal activated()
        implicitWidth: statGrid.implicitWidth
        implicitHeight: statGrid.implicitHeight
        Grid {
            id: statGrid
            anchors.centerIn: parent
            columns: root.vertical ? 1 : 2
            spacing: root.vertical ? 1 : 5
            horizontalItemAlignment: Grid.AlignHCenter
            verticalItemAlignment: Grid.AlignVCenter
            Text {
                text: stat.icon
                color: stat.iconColor
                font.family: Theme.iconFont
                font.pixelSize: Theme.fontSize + (root.vertical ? 4 : 3)
            }
            Label {
                visible: stat.showValue && stat.value !== ""
                text: stat.value
                font.pixelSize: root.vertical ? Theme.fontSize - 1 : Theme.fontSize + 1
                font.bold: root.vertical
            }
        }
        MouseArea {
            anchors.fill: parent
            visible: stat.clickable
            cursorShape: Qt.PointingHandCursor
            onClicked: stat.activated()
        }
    }

    // A command whose output is read every `every` ms.
    component Poll: Process {
        id: poll
        property int every: 5000
        property string out: ""
        stdout: StdioCollector { onStreamFinished: poll.out = text.trim() }
        property Timer timer: Timer {
            interval: poll.every
            running: true
            repeat: true
            triggeredOnStart: true
            onTriggered: poll.running = true
        }
    }

    Component {
        id: launcherC
        Label {
            text: Theme.distroGlyph
            color: Theme.accent
            font.family: Theme.iconFont
            font.pixelSize: Theme.fontSize + 6
            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: Quickshell.execDetached(["sh", "-c", Theme.launcher]) }
        }
    }
    Component {
        id: workspacesC
        Grid {
            columns: root.vertical ? 1 : 10
            spacing: 4
            Repeater {
                model: Hyprland.workspaces
                delegate: Rectangle {
                    required property var modelData
                    readonly property bool active: Hyprland.focusedMonitor && Hyprland.focusedMonitor.activeWorkspace
                                                   && Hyprland.focusedMonitor.activeWorkspace.id === modelData.id
                    visible: modelData.id > 0
                    width: root.vertical ? 18 : (active ? 26 : 18)
                    height: root.vertical ? (active ? 26 : 18) : 18
                    radius: 9
                    color: active ? Theme.accent : Qt.rgba(Theme.fg.r, Theme.fg.g, Theme.fg.b, 0.15)
                    Behavior on width { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
                    Behavior on height { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
                    Text { anchors.centerIn: parent; text: modelData.id; color: active ? Theme.bg : Theme.fg; font.pixelSize: Theme.fontSize - 1; font.family: Theme.font }
                    MouseArea { anchors.fill: parent; onClicked: Quickshell.execDetached(["/usr/local/lib/linux-factory/hypr-do", "workspace", String(modelData.id)]) }
                }
            }
        }
    }
    Component {
        id: titleC
        Item {
            readonly property string title: ToplevelManager.activeToplevel ? ToplevelManager.activeToplevel.title : ""
            property bool shown: title !== ""
            implicitWidth: root.vertical ? t.height : t.width
            implicitHeight: root.vertical ? t.width : t.height
            Label {
                id: t
                anchors.centerIn: parent
                rotation: root.vertical ? 90 : 0
                text: parent.title
                font.bold: !root.vertical
                opacity: root.vertical ? 0.75 : 1
                elide: Text.ElideRight
                width: Math.min(implicitWidth, root.vertical ? 260 : 420)
            }
        }
    }
    Component {
        id: mediaC
        Stat {
            readonly property var player: Mpris.players.values.length > 0 ? Mpris.players.values[0] : null
            property bool shown: player !== null
            icon: player && player.isPlaying ? root.g(0xf075a) : root.g(0xf03e4)
            value: player && !root.vertical ? (player.trackTitle.length > 32 ? player.trackTitle.slice(0, 31) + "…" : player.trackTitle) : ""
            clickable: true
            onActivated: if (player) player.togglePlaying()
        }
    }
    Component {
        id: clockC
        Label {
            SystemClock { id: c1; precision: SystemClock.Minutes }
            text: root.vertical
                  ? c1.date.toLocaleString(Theme.locale, Theme.clock24h ? "HH" : "hh") + "\n" + c1.date.toLocaleString(Theme.locale, "mm")
                  : c1.date.toLocaleString(Theme.locale, Theme.clock24h ? "HH:mm" : "hh:mm AP")
            horizontalAlignment: Text.AlignHCenter
            lineHeight: 0.9
            font.bold: true
            font.pixelSize: root.vertical ? Theme.fontSize + 2 : Theme.fontSize + 1
        }
    }
    Component {
        id: dateC
        Label {
            SystemClock { id: c2; precision: SystemClock.Hours }
            text: c2.date.toLocaleString(Theme.locale, root.vertical ? "d\nMMM" : "ddd d MMM")
            horizontalAlignment: Text.AlignHCenter
            font.pixelSize: root.vertical ? Theme.fontSize - 1 : Theme.fontSize + 1
        }
    }
    Component {
        id: weatherC
        Stat {
            Poll {
                id: wx
                every: 1800000
                command: ["sh", "-c", "curl -sf --max-time 8 'https://wttr.in/" + encodeURIComponent(Theme.weatherCity) + "?format=%t' | tr -d '+'"]
            }
            icon: root.g(0xf0590)
            value: wx.out
            property bool shown: wx.out !== "" && wx.out.indexOf("Unknown") < 0
        }
    }
    Component {
        id: cpuC
        Stat {
            id: cpuStat
            property var last: null
            icon: root.g(0xf4bc)
            value: "0%"
            Process {
                id: cpuProc
                command: ["head", "-1", "/proc/stat"]
                stdout: StdioCollector {
                    id: cpuOut
                    onStreamFinished: {
                        const f = cpuOut.text.trim().split(/\s+/).slice(1).map(Number);
                        const idle = f[3] + (f[4] || 0), total = f.reduce((a, b) => a + b, 0);
                        if (cpuStat.last && total > cpuStat.last.total)
                            cpuStat.value = Math.round(100 * (1 - (idle - cpuStat.last.idle) / (total - cpuStat.last.total))) + (root.vertical ? "" : "%");
                        cpuStat.last = { total: total, idle: idle };
                    }
                }
            }
            Timer { interval: 3000; running: true; repeat: true; triggeredOnStart: true; onTriggered: cpuProc.running = true }
        }
    }
    Component {
        id: memC
        Stat {
            Poll {
                id: mem
                every: 5000
                command: ["sh", "-c", "awk '/^MemTotal:/{t=$2} /^MemAvailable:/{a=$2} END{if(t>0) printf \"%d\", 100*(1-a/t)}' /proc/meminfo"]
            }
            icon: root.g(0xefc5)
            value: mem.out === "" ? "" : mem.out + (root.vertical ? "" : "%")
        }
    }
    Component {
        id: tempC
        Stat {
            Poll {
                id: temp
                every: 5000
                command: ["sh", "-c", "for z in /sys/class/thermal/thermal_zone*/temp; do cat \"$z\"; done 2>/dev/null | sort -n | tail -1 | awk '{printf \"%d\", $1/1000}'"]
            }
            property bool shown: temp.out !== ""
            icon: root.g(0xf2c9)
            value: temp.out + "°"
        }
    }
    Component {
        id: diskC
        Stat {
            Poll { id: disk; every: 60000; command: ["sh", "-c", "df --output=pcent / | tail -1 | tr -dc 0-9"] }
            icon: root.g(0xf02ca)
            value: disk.out === "" ? "" : disk.out + (root.vertical ? "" : "%")
        }
    }
    Component {
        id: netC
        Stat {
            Poll { id: net; every: 10000; command: ["sh", "-c", "nmcli -t -f NAME,TYPE connection show --active | grep -v ':loopback$' | head -1 | cut -d: -f1"] }
            icon: net.out === "" ? root.g(0xf05aa) : root.g(0xf05a9)
            value: root.vertical ? "" : (net.out === "" ? "offline" : net.out)
            clickable: true
            onActivated: Quickshell.execDetached(["sh", "-c", Theme.terminal + " -e nmtui"])
        }
    }
    Component {
        id: btC
        Stat {
            Poll { id: bt; every: 15000; command: ["sh", "-c", "bluetoothctl show 2>/dev/null | grep -q 'Powered: yes' && echo on"] }
            icon: bt.out === "on" ? root.g(0xf00af) : root.g(0xf00b2)
            value: ""
            clickable: true
            onActivated: Quickshell.execDetached(["sh", "-c", "blueman-manager || " + Theme.terminal + " -e bluetoothctl"])
        }
    }
    Component {
        id: volumeC
        Stat {
            readonly property var sink: Pipewire.defaultAudioSink
            PwObjectTracker { objects: [Pipewire.defaultAudioSink] }
            property bool shown: !!(sink && sink.audio)
            icon: sink && sink.audio && sink.audio.muted ? root.g(0xf0581) : root.g(0xf057e)
            value: sink && sink.audio && !sink.audio.muted ? Math.round(sink.audio.volume * 100) + (root.vertical ? "" : "%") : ""
            clickable: true
            onActivated: Quickshell.execDetached(["pavucontrol"])
        }
    }
    Component {
        id: batteryC
        Stat {
            readonly property var dev: UPower.displayDevice
            readonly property int level: dev ? Math.round(dev.percentage * 100) : 0
            property bool shown: !!(dev && dev.isLaptopBattery)
            icon: level > 90 ? root.g(0xf0079) : level > 60 ? root.g(0xf0080) : level > 30 ? root.g(0xf007d) : level > 10 ? root.g(0xf007a) : root.g(0xf0083)
            iconColor: level <= 15 ? Theme.urgent : Theme.accent2
            value: level + (root.vertical ? "" : "%")
        }
    }
    Component {
        id: trayC
        Grid {
            columns: root.vertical ? 1 : 12
            spacing: 6
            Repeater {
                model: SystemTray.items
                delegate: IconImage {
                    required property var modelData
                    implicitSize: 16
                    source: modelData.icon
                    MouseArea { anchors.fill: parent; onClicked: modelData.activate() }
                }
            }
        }
    }
    Component {
        id: notifC
        Stat {
            icon: root.g(0xf009a)
            value: ""
            clickable: true
            onActivated: Quickshell.execDetached(["sh", "-c", "swaync-client -t -sw || makoctl restore"])
        }
    }
    Component {
        id: powerC
        Label {
            text: "⏻"
            color: Theme.urgent
            font.family: Theme.iconFont
            font.pixelSize: Theme.fontSize + 3
            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: Quickshell.execDetached([Theme.powermenu]) }
        }
    }
}
