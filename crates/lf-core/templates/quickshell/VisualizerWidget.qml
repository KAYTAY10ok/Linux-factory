// Linux Factory — audio visualizer widget (cava, raw output): bars, mirror, wave or dots.
import QtQuick
import Quickshell
import Quickshell.Io

Card {
    id: root
    property string style: "bars"
    property int barCount: 24
    property int gap: 3
    property real sensitivity: 1
    property string configName: "lf-widget-0"
    // Flat bars until cava speaks (or when nothing plays).
    property var values: new Array(barCount).fill(0)

    Process {
        command: ["cava", "-p", Quickshell.env("HOME") + "/.config/cava/" + root.configName + ".conf"]
        running: true
        stdout: SplitParser {
            onRead: data => root.values = data.split(";").filter(s => s.length > 0).map(n => Math.min(1, Number(n) / 100 * root.sensitivity))
        }
    }

    // Bars rise from the bottom; mirror grows from the middle; dots are bars' tops.
    Row {
        id: bars
        visible: root.style !== "wave"
        anchors.fill: parent
        spacing: root.gap
        Repeater {
            model: root.style !== "wave" ? root.values.length : 0
            delegate: Item {
                id: slot
                required property int index
                readonly property real v: root.values[index] || 0
                width: (bars.width - (root.values.length - 1) * bars.spacing) / Math.max(1, root.values.length)
                height: bars.height
                Rectangle {
                    readonly property real h: root.style === "dots" ? width : Math.max(3, slot.height * slot.v)
                    width: parent.width
                    height: h
                    y: root.style === "mirror" ? (slot.height - h) / 2
                     : root.style === "dots" ? (slot.height - h) * (1 - slot.v)
                     : slot.height - h
                    radius: root.style === "dots" ? width / 2 : Math.min(3, width / 2)
                    gradient: Gradient {
                        GradientStop { position: 0; color: root.accent }
                        GradientStop { position: 1; color: Theme.accent2 }
                    }
                }
            }
        }
    }

    Canvas {
        id: wave
        visible: root.style === "wave"
        anchors.fill: parent
        property var v: root.style === "wave" ? root.values : []
        onVChanged: requestPaint()
        onPaint: {
            const ctx = getContext("2d");
            ctx.reset();
            const n = v.length;
            if (n < 2) return;
            ctx.beginPath();
            for (let i = 0; i < n; i++) {
                const x = i / (n - 1) * width;
                const y = height - 2 - v[i] * (height - 4);
                if (i === 0) ctx.moveTo(x, y);
                else {
                    const px = (i - 1) / (n - 1) * width;
                    const py = height - 2 - v[i - 1] * (height - 4);
                    ctx.quadraticCurveTo(px, py, (px + x) / 2, (py + y) / 2);
                }
            }
            ctx.lineWidth = 3;
            ctx.strokeStyle = root.accent;
            ctx.stroke();
            ctx.lineTo(width, height);
            ctx.lineTo(0, height);
            ctx.closePath();
            ctx.globalAlpha = 0.25;
            ctx.fillStyle = Theme.accent2;
            ctx.fill();
        }
    }
}
