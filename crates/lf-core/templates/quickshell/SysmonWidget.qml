// Linux Factory — system monitor: processor, memory, swap, disk, temperature.
import QtQuick
import Quickshell
import Quickshell.Io

Card {
    id: root
    property var metrics: ["cpu", "mem"]
    property string layout: "bars"
    property int interval: 2
    property string diskPath: "/"
    property var values: ({ cpu: 0, mem: 0, swap: 0, disk: 0, temp: 0 })
    property var last: null

    function update(raw) {
        const v = Object.assign({}, root.values);
        let mt = 0, ma = 0, st = 0, sf = 0;
        for (const line of raw.trim().split("\n")) {
            const p = line.trim().split(/\s+/);
            if (p[0] === "cpu") {
                const f = p.slice(1).map(Number);
                const idle = f[3] + (f[4] || 0);
                const total = f.reduce((a, b) => a + b, 0);
                if (root.last && total > root.last.total)
                    v.cpu = Math.max(0, Math.min(1, 1 - (idle - root.last.idle) / (total - root.last.total)));
                root.last = { total: total, idle: idle };
            } else if (p[0] === "MemTotal:") mt = Number(p[1]);
            else if (p[0] === "MemAvailable:") ma = Number(p[1]);
            else if (p[0] === "SwapTotal:") st = Number(p[1]);
            else if (p[0] === "SwapFree:") sf = Number(p[1]);
            else if (p[0] === "disk") v.disk = Number(p[1].replace("%", "")) / 100;
            else if (p[0] === "temp") v.temp = Number(p[1]) / 1000;
        }
        if (mt > 0) v.mem = 1 - ma / mt;
        v.swap = st > 0 ? 1 - sf / st : 0;
        root.values = v;
    }

    Process {
        id: proc
        command: ["sh", "-c", "head -1 /proc/stat; grep -E '^(MemTotal|MemAvailable|SwapTotal|SwapFree):' /proc/meminfo; "
            + "printf 'disk %s\\n' \"$(df -P \"$1\" | awk 'NR==2 {print $5}')\"; "
            + "t=$(cat /sys/class/hwmon/hwmon*/temp1_input /sys/class/thermal/thermal_zone*/temp 2>/dev/null | sort -n | tail -1); "
            + "[ -n \"$t\" ] && echo \"temp $t\"", "sh", root.diskPath]
        stdout: StdioCollector { id: out; onStreamFinished: root.update(out.text) }
    }
    Timer { interval: Math.max(1, root.interval) * 1000; running: true; repeat: true; triggeredOnStart: true; onTriggered: proc.running = true }

    readonly property var names: Theme.lang === "fr"
        ? { cpu: "CPU", mem: "RAM", swap: "Swap", disk: "Disque", temp: "Temp." }
        : { cpu: "CPU", mem: "RAM", swap: "Swap", disk: "Disk", temp: "Temp" }
    function ratio(key) {
        return key === "temp" ? Math.min(1, root.values.temp / 100) : root.values[key] || 0;
    }
    function shown(key) {
        return key === "temp" ? Math.round(root.values.temp) + "°" : Math.round((root.values[key] || 0) * 100) + "%";
    }

    // Bars.
    Column {
        visible: root.layout === "bars"
        anchors.verticalCenter: parent.verticalCenter
        width: parent.width
        spacing: Math.max(6, root.innerHeight / Math.max(1, root.metrics.length) * 0.2)
        Repeater {
            model: root.layout === "bars" ? root.metrics : []
            delegate: Column {
                id: metric
                required property var modelData
                width: parent.width
                spacing: 5
                Item {
                    width: parent.width
                    height: label.height
                    Text { id: label; text: root.names[metric.modelData] || metric.modelData; color: Theme.muted; font.family: Theme.font; font.pixelSize: root.px(1) }
                    Text { anchors.right: parent.right; text: root.shown(metric.modelData); color: Theme.fg; font.family: Theme.font; font.bold: true; font.pixelSize: root.px(1) }
                }
                Rectangle {
                    width: parent.width
                    height: Math.max(4, Math.round(7 * root.textScale))
                    radius: height / 2
                    color: Qt.rgba(Theme.fg.r, Theme.fg.g, Theme.fg.b, 0.12)
                    Rectangle {
                        width: parent.width * root.ratio(metric.modelData)
                        height: parent.height
                        radius: parent.radius
                        gradient: Gradient {
                            orientation: Gradient.Horizontal
                            GradientStop { position: 0; color: Theme.accent2 }
                            GradientStop { position: 1; color: root.accent }
                        }
                        Behavior on width { NumberAnimation { duration: 500; easing.type: Easing.OutCubic } }
                    }
                }
            }
        }
    }

    // Rings, or big numbers.
    Row {
        id: cells
        visible: root.layout !== "bars"
        anchors.centerIn: parent
        readonly property real cell: Math.min(root.innerHeight, (root.innerWidth - spacing * (root.metrics.length - 1)) / Math.max(1, root.metrics.length))
        spacing: Math.round(root.innerWidth * 0.04)
        Repeater {
            model: root.layout !== "bars" ? root.metrics : []
            delegate: Item {
                id: cellItem
                required property var modelData
                width: cells.cell
                height: cells.cell
                Ring {
                    visible: root.layout === "rings"
                    anchors.fill: parent
                    value: root.ratio(cellItem.modelData)
                    color: root.accent
                    label: root.shown(cellItem.modelData)
                    caption: root.names[cellItem.modelData] || cellItem.modelData
                    fontSize: Math.max(8, Math.round(parent.height * 0.2 * root.textScale))
                }
                Column {
                    visible: root.layout === "text"
                    anchors.centerIn: parent
                    Text {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: root.shown(cellItem.modelData)
                        color: root.accent
                        font.family: Theme.font
                        font.bold: true
                        font.pixelSize: Math.max(8, Math.round(cellItem.height * 0.3 * root.textScale))
                    }
                    Text {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: root.names[cellItem.modelData] || cellItem.modelData
                        color: Theme.muted
                        font.family: Theme.font
                        font.pixelSize: root.px(0)
                    }
                }
            }
        }
    }
}
