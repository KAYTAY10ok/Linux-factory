// Linux Factory — CPU and memory usage widget.
import QtQuick
import Quickshell
import Quickshell.Io

Card {
    id: root
    property real cpu: 0
    property real mem: 0
    property var last: null

    function update(raw) {
        const lines = raw.trim().split("\n");
        const f = lines[0].split(/\s+/).slice(1).map(Number);
        const idle = f[3] + (f[4] || 0);
        const total = f.reduce((a, b) => a + b, 0);
        if (root.last) {
            const dt = total - root.last.total;
            if (dt > 0) root.cpu = Math.max(0, Math.min(1, 1 - (idle - root.last.idle) / dt));
        }
        root.last = { total: total, idle: idle };
        let mt = 0, ma = 0;
        for (const l of lines.slice(1)) {
            const p = l.split(/\s+/);
            if (p[0] === "MemTotal:") mt = Number(p[1]);
            if (p[0] === "MemAvailable:") ma = Number(p[1]);
        }
        if (mt > 0) root.mem = 1 - ma / mt;
    }

    Process {
        id: proc
        command: ["sh", "-c", "head -1 /proc/stat; grep -E '^(MemTotal|MemAvailable):' /proc/meminfo"]
        stdout: StdioCollector { id: out; onStreamFinished: root.update(out.text) }
    }
    Timer { interval: 2000; running: true; repeat: true; triggeredOnStart: true; onTriggered: proc.running = true }

    Column {
        anchors.fill: parent
        anchors.margins: 14
        spacing: 12
        Repeater {
            model: [{ label: "CPU", key: "cpu" }, { label: "RAM", key: "mem" }]
            delegate: Column {
                required property var modelData
                readonly property real value: modelData.key === "cpu" ? root.cpu : root.mem
                width: parent.width
                spacing: 5
                Item {
                    width: parent.width
                    height: label.height
                    Text { id: label; text: modelData.label; color: Theme.muted; font.family: Theme.font; font.pixelSize: Theme.fontSize + 1 }
                    Text { anchors.right: parent.right; text: Math.round(value * 100) + "%"; color: Theme.fg; font.family: Theme.font; font.bold: true; font.pixelSize: Theme.fontSize + 1 }
                }
                Rectangle {
                    width: parent.width
                    height: 7
                    radius: 4
                    color: Qt.rgba(Theme.fg.r, Theme.fg.g, Theme.fg.b, 0.12)
                    Rectangle {
                        width: parent.width * value
                        height: parent.height
                        radius: 4
                        gradient: Gradient {
                            orientation: Gradient.Horizontal
                            GradientStop { position: 0; color: Theme.accent2 }
                            GradientStop { position: 1; color: Theme.accent }
                        }
                        Behavior on width { NumberAnimation { duration: 500; easing.type: Easing.OutCubic } }
                    }
                }
            }
        }
    }
}
