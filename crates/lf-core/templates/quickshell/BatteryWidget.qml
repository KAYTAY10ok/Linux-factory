// Linux Factory — battery widget (UPower): a ring, a bar or a number.
import QtQuick
import Quickshell.Services.UPower

Card {
    id: root
    property string layout: "ring"
    property bool showTime: true

    readonly property var dev: UPower.displayDevice
    readonly property bool present: dev !== null && dev.ready && dev.isLaptopBattery
    readonly property real level: {
        if (!present) return 0;
        if (dev.energyCapacity > 0) return Math.max(0, Math.min(1, dev.energy / dev.energyCapacity));
        return dev.percentage > 1 ? dev.percentage / 100 : dev.percentage;
    }
    readonly property bool charging: present && (dev.state === UPowerDeviceState.Charging || dev.state === UPowerDeviceState.FullyCharged)
    readonly property color tint: !present ? root.muted : charging ? Theme.accent2 : level < 0.15 ? Theme.urgent : root.accent
    readonly property string percent: present ? Math.round(level * 100) + "%" : (Theme.lang === "fr" ? "Secteur" : "AC")
    readonly property string remaining: {
        if (!present || !showTime) return "";
        const s = charging ? dev.timeToFull : dev.timeToEmpty;
        if (!(s > 0)) return charging ? (Theme.lang === "fr" ? "En charge" : "Charging") : "";
        const h = Math.floor(s / 3600), m = Math.round((s % 3600) / 60);
        const t = h > 0 ? h + " h " + String(m).padStart(2, "0") : m + " min";
        return charging ? (Theme.lang === "fr" ? "Pleine dans " : "Full in ") + t : t;
    }

    Ring {
        textColor: root.fg
        mutedColor: root.muted
        family: root.fontFamily
        visible: root.layout === "ring"
        readonly property real side: Math.min(root.innerWidth, root.innerHeight - (timeText.visible ? timeText.height + 4 : 0))
        width: side
        height: side
        anchors.horizontalCenter: parent.horizontalCenter
        value: root.level
        color: root.tint
        label: (root.charging ? "⚡" : "") + root.percent
        // "AC" / "Secteur" without a battery: smaller, to stay inside the ring.
        fontSize: Math.max(8, Math.round(side * (root.present ? 0.2 : 0.12) * root.textScale))
    }

    Column {
        visible: root.layout !== "ring"
        anchors.centerIn: parent
        width: parent.width
        spacing: 6
        Text {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: (root.charging ? "⚡ " : "") + root.percent
            color: root.layout === "text" ? root.tint : root.fg
            font.family: root.fontFamily
            font.bold: true
            font.pixelSize: Math.round(root.innerHeight * (root.layout === "text" ? 0.4 : 0.26) * root.textScale)
            fontSizeMode: Text.HorizontalFit
            minimumPixelSize: 8
        }
        Rectangle {
            visible: root.layout === "bar"
            width: parent.width
            height: Math.max(6, root.innerHeight * 0.16)
            radius: height / 2
            color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.12)
            Rectangle {
                width: parent.width * root.level
                height: parent.height
                radius: parent.radius
                color: root.tint
                Behavior on width { NumberAnimation { duration: 500 } }
            }
        }
    }

    Text {
        id: timeText
        visible: root.remaining !== ""
        anchors.bottom: parent.bottom
        anchors.horizontalCenter: parent.horizontalCenter
        text: root.remaining
        color: root.muted
        font.family: root.fontFamily
        font.pixelSize: root.px(-1)
    }
}
