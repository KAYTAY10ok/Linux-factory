// Linux Factory — one module of the Quickshell bar.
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
    property int barHeight: 28
    implicitWidth: loader.item ? loader.item.implicitWidth + (pill ? 22 : 8) : 0
    implicitHeight: barHeight - 6
    visible: loader.item !== null && loader.item.visible

    Rectangle {
        anchors.fill: parent
        visible: root.pill
        radius: Math.min(Theme.rounding, height / 2)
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
            case "cpu": return cpuC;
            case "memory": return memC;
            case "network": return netC;
            case "volume": return volumeC;
            case "battery": return batteryC;
            case "tray": return trayC;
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

    Component {
        id: launcherC
        Label {
            text: Theme.distroGlyph
            color: Theme.accent
            font.pixelSize: Theme.fontSize + 5
            MouseArea { anchors.fill: parent; onClicked: Quickshell.execDetached(["sh", "-c", Theme.launcher]) }
        }
    }
    Component {
        id: workspacesC
        Row {
            spacing: 4
            Repeater {
                model: Hyprland.workspaces
                delegate: Rectangle {
                    required property var modelData
                    readonly property bool active: Hyprland.focusedMonitor && Hyprland.focusedMonitor.activeWorkspace
                                                   && Hyprland.focusedMonitor.activeWorkspace.id === modelData.id
                    visible: modelData.id > 0
                    width: active ? 26 : 18
                    height: 18
                    radius: 9
                    color: active ? Theme.accent : Qt.rgba(Theme.fg.r, Theme.fg.g, Theme.fg.b, 0.15)
                    Behavior on width { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
                    Text { anchors.centerIn: parent; text: modelData.id; color: active ? Theme.bg : Theme.fg; font.pixelSize: Theme.fontSize - 1; font.family: Theme.font }
                    MouseArea { anchors.fill: parent; onClicked: Quickshell.execDetached(["/usr/local/lib/linux-factory/hypr-do", "workspace", String(modelData.id)]) }
                }
            }
        }
    }
    Component {
        id: titleC
        Label {
            text: ToplevelManager.activeToplevel ? ToplevelManager.activeToplevel.title : ""
            font.bold: true
            elide: Text.ElideRight
            width: Math.min(implicitWidth, 420)
        }
    }
    Component {
        id: mediaC
        Label {
            readonly property var player: Mpris.players.values.length > 0 ? Mpris.players.values[0] : null
            visible: player !== null
            text: player ? (player.isPlaying ? "♪  " : "⏸  ") + player.trackTitle : ""
            color: Theme.accent2
            elide: Text.ElideRight
            width: Math.min(implicitWidth, 260)
            MouseArea { anchors.fill: parent; onClicked: if (parent.player) parent.player.togglePlaying() }
        }
    }
    Component {
        id: clockC
        Label {
            SystemClock { id: c1; precision: SystemClock.Minutes }
            text: c1.date.toLocaleString(Theme.locale, Theme.clock24h ? "HH:mm" : "hh:mm AP")
            font.bold: true
        }
    }
    Component {
        id: dateC
        Label {
            SystemClock { id: c2; precision: SystemClock.Hours }
            text: c2.date.toLocaleString(Theme.locale, "ddd d MMM")
        }
    }
    Component {
        id: cpuC
        Label {
            id: cpuLabel
            property var last: null
            text: "CPU 0%"
            Process {
                id: cpuProc
                command: ["head", "-1", "/proc/stat"]
                stdout: StdioCollector {
                    id: cpuOut
                    onStreamFinished: {
                        const f = cpuOut.text.trim().split(/\s+/).slice(1).map(Number);
                        const idle = f[3] + (f[4] || 0), total = f.reduce((a, b) => a + b, 0);
                        if (cpuLabel.last && total > cpuLabel.last.total)
                            cpuLabel.text = "CPU " + Math.round(100 * (1 - (idle - cpuLabel.last.idle) / (total - cpuLabel.last.total))) + "%";
                        cpuLabel.last = { total: total, idle: idle };
                    }
                }
            }
            Timer { interval: 3000; running: true; repeat: true; triggeredOnStart: true; onTriggered: cpuProc.running = true }
        }
    }
    Component {
        id: memC
        Label {
            id: memLabel
            text: "RAM"
            Process {
                id: memProc
                command: ["sh", "-c", "grep -E '^(MemTotal|MemAvailable):' /proc/meminfo | awk '{print $2}'"]
                stdout: StdioCollector {
                    id: memOut
                    onStreamFinished: {
                        const v = memOut.text.trim().split("\n").map(Number);
                        if (v.length === 2 && v[0] > 0) memLabel.text = "RAM " + Math.round(100 * (1 - v[1] / v[0])) + "%";
                    }
                }
            }
            Timer { interval: 5000; running: true; repeat: true; triggeredOnStart: true; onTriggered: memProc.running = true }
        }
    }
    Component {
        id: netC
        Label {
            id: netLabel
            text: "…"
            Process {
                id: netProc
                command: ["sh", "-c", "nmcli -t -f NAME connection show --active | grep -v '^lo$' | head -1"]
                stdout: StdioCollector { id: netOut; onStreamFinished: netLabel.text = netOut.text.trim() === "" ? "offline" : netOut.text.trim() }
            }
            Timer { interval: 10000; running: true; repeat: true; triggeredOnStart: true; onTriggered: netProc.running = true }
            MouseArea { anchors.fill: parent; onClicked: Quickshell.execDetached(["sh", "-c", Theme.terminal + " -e nmtui"]) }
        }
    }
    Component {
        id: volumeC
        Label {
            readonly property var sink: Pipewire.defaultAudioSink
            PwObjectTracker { objects: [Pipewire.defaultAudioSink] }
            text: sink && sink.audio ? (sink.audio.muted ? "muted" : "VOL " + Math.round(sink.audio.volume * 100) + "%") : ""
            MouseArea { anchors.fill: parent; onClicked: Quickshell.execDetached(["pavucontrol"]) }
        }
    }
    Component {
        id: batteryC
        Label {
            readonly property var dev: UPower.displayDevice
            visible: dev && dev.isLaptopBattery
            text: dev ? "BAT " + Math.round(dev.percentage * 100) + "%" : ""
        }
    }
    Component {
        id: trayC
        Row {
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
        id: powerC
        Label {
            text: "⏻"
            color: Theme.urgent
            font.pixelSize: Theme.fontSize + 3
            MouseArea { anchors.fill: parent; onClicked: Quickshell.execDetached([Theme.powermenu]) }
        }
    }
}
