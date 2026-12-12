// Linux Factory — a progress ring with its value in the middle.
import QtQuick

Item {
    id: ring
    property real value: 0
    property color color: Theme.accent
    property color textColor: Theme.fg
    property color mutedColor: Theme.muted
    property string family: Theme.font
    property color track: Qt.rgba(textColor.r, textColor.g, textColor.b, 0.12)
    property real thickness: Math.max(3, width * 0.09)
    property string label: ""
    property string caption: ""
    property int fontSize: 12
    property real shown: value
    Behavior on shown { NumberAnimation { duration: 500; easing.type: Easing.OutCubic } }
    onShownChanged: arc.requestPaint()
    onColorChanged: arc.requestPaint()

    Canvas {
        id: arc
        anchors.fill: parent
        onPaint: {
            const ctx = getContext("2d");
            const r = Math.min(width, height) / 2 - ring.thickness / 2;
            ctx.reset();
            ctx.lineWidth = ring.thickness;
            ctx.lineCap = "round";
            ctx.strokeStyle = ring.track;
            ctx.beginPath();
            ctx.arc(width / 2, height / 2, r, 0, 2 * Math.PI);
            ctx.stroke();
            const v = Math.max(0, Math.min(1, ring.shown));
            if (v > 0) {
                ctx.strokeStyle = ring.color;
                ctx.beginPath();
                ctx.arc(width / 2, height / 2, r, -Math.PI / 2, -Math.PI / 2 + v * 2 * Math.PI);
                ctx.stroke();
            }
        }
    }
    Column {
        anchors.centerIn: parent
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: ring.label
            color: ring.textColor
            font.family: ring.family
            font.bold: true
            font.pixelSize: ring.fontSize
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            visible: ring.caption !== ""
            text: ring.caption
            color: ring.mutedColor
            font.family: ring.family
            font.pixelSize: Math.max(6, Math.round(ring.fontSize * 0.7))
        }
    }
}
