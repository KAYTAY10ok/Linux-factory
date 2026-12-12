// Linux Factory — system monitor: processor, memory, swap, disk, temperature,
// as bars, rings, numbers, tiles that fill up, or graphs of the last minutes.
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
    // The last samples of each measure (0..1), oldest first.
    property var history: ({ cpu: [], mem: [], swap: [], disk: [], temp: [] })
    readonly property int keep: 48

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
        const h = {};
        for (const k of ["cpu", "mem", "swap", "disk", "temp"])
            h[k] = root.history[k].concat([k === "temp" ? Math.min(1, v.temp / 100) : v[k]]).slice(-root.keep);
        root.history = h;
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
                    Text { id: label; text: root.names[metric.modelData] || metric.modelData; color: root.muted; font.family: root.fontFamily; font.pixelSize: root.px(1) }
                    Text { anchors.right: parent.right; text: root.shown(metric.modelData); color: root.fg; font.family: root.fontFamily; font.bold: true; font.pixelSize: root.px(1) }
                }
                Rectangle {
                    width: parent.width
                    height: Math.max(4, Math.round(7 * root.textScale))
                    radius: height / 2
                    color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.12)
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
        visible: root.layout === "rings" || root.layout === "text"
        anchors.centerIn: parent
        readonly property real cell: Math.min(root.innerHeight, (root.innerWidth - spacing * (root.metrics.length - 1)) / Math.max(1, root.metrics.length))
        spacing: Math.round(root.innerWidth * 0.04)
        Repeater {
            model: root.layout === "rings" || root.layout === "text" ? root.metrics : []
            delegate: Item {
                id: cellItem
                required property var modelData
                width: cells.cell
                height: cells.cell
                Ring {
                    textColor: root.fg
                    mutedColor: root.muted
                    family: root.fontFamily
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
                        font.family: root.fontFamily
                        font.bold: true
                        font.pixelSize: Math.max(8, Math.round(cellItem.height * 0.3 * root.textScale))
                    }
                    Text {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: root.names[cellItem.modelData] || cellItem.modelData
                        color: root.muted
                        font.family: root.fontFamily
                        font.pixelSize: root.px(0)
                    }
                }
            }
        }
    }

    // Tiles: one card per measure, filled from the bottom.
    Row {
        id: tiles
        visible: root.layout === "tiles"
        anchors.fill: parent
        spacing: Math.max(4, Math.round(root.innerWidth * 0.03))
        Repeater {
            model: root.layout === "tiles" ? root.metrics : []
            delegate: Rectangle {
                id: tile
                required property var modelData
                width: (tiles.width - tiles.spacing * (root.metrics.length - 1)) / Math.max(1, root.metrics.length)
                height: tiles.height
                radius: Math.max(4, root.cardRadius * 0.6)
                color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.07)
                clip: true
                Rectangle {
                    anchors.bottom: parent.bottom
                    width: parent.width
                    height: Math.max(0, parent.height * root.ratio(tile.modelData))
                    radius: Math.min(tile.radius, height / 2)
                    gradient: Gradient {
                        GradientStop { position: 0; color: root.accent }
                        GradientStop { position: 1; color: Qt.rgba(root.accent.r, root.accent.g, root.accent.b, 0.55) }
                    }
                    Behavior on height { NumberAnimation { duration: 600; easing.type: Easing.OutCubic } }
                }
                Text {
                    x: Math.round(tile.width * 0.1)
                    y: Math.round(tile.width * 0.08)
                    text: root.names[tile.modelData] || tile.modelData
                    color: root.muted
                    font.family: root.fontFamily
                    font.pixelSize: root.px(0)
                }
                Text {
                    x: Math.round(tile.width * 0.1)
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: Math.round(tile.width * 0.08)
                    text: root.shown(tile.modelData)
                    color: root.fg
                    font.family: root.fontFamily
                    font.bold: true
                    font.pixelSize: Math.max(8, Math.round(Math.min(tile.width * 0.28, tile.height * 0.3) * root.textScale))
                }
            }
        }
    }

    // Graphs: each measure over the last minutes.
    Column {
        id: graphs
        visible: root.layout === "graph"
        anchors.fill: parent
        spacing: Math.max(4, Math.round(root.innerHeight * 0.05))
        Repeater {
            model: root.layout === "graph" ? root.metrics : []
            delegate: Item {
                id: row
                required property var modelData
                width: graphs.width
                height: (graphs.height - graphs.spacing * (root.metrics.length - 1)) / Math.max(1, root.metrics.length)
                Text {
                    id: gname
                    text: root.names[row.modelData] || row.modelData
                    color: root.muted
                    font.family: root.fontFamily
                    font.pixelSize: root.px(0)
                }
                Text {
                    anchors.right: parent.right
                    text: root.shown(row.modelData)
                    color: root.fg
                    font.family: root.fontFamily
                    font.bold: true
                    font.pixelSize: root.px(0)
                }
                Canvas {
                    id: plot
                    anchors.top: gname.bottom
                    anchors.topMargin: 2
                    width: parent.width
                    height: Math.max(4, parent.height - gname.height - 2)
                    property var points: root.history[row.modelData] || []
                    onPointsChanged: requestPaint()
                    onPaint: {
                        const ctx = getContext("2d");
                        ctx.reset();
                        const n = points.length;
                        if (n < 2) return;
                        const step = width / (root.keep - 1);
                        const x0 = width - (n - 1) * step;
                        ctx.beginPath();
                        for (let i = 0; i < n; i++) {
                            const x = x0 + i * step;
                            const y = height - 1 - points[i] * (height - 2);
                            if (i === 0) ctx.moveTo(x, y);
                            else ctx.lineTo(x, y);
                        }
                        ctx.lineWidth = Math.max(1.5, height * 0.04);
                        ctx.lineJoin = "round";
                        ctx.strokeStyle = root.accent;
                        ctx.stroke();
                        ctx.lineTo(width, height);
                        ctx.lineTo(x0, height);
                        ctx.closePath();
                        ctx.globalAlpha = 0.22;
                        ctx.fillStyle = root.accent;
                        ctx.fill();
                    }
                }
            }
        }
    }
}
