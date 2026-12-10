// Linux Factory — clock widget: digital, stacked, analog, minimal or greeting.
import QtQuick
import Quickshell

Card {
    id: root
    property string layout: "digital"
    property bool seconds: false
    property string hours: "bar"
    property bool showDate: true
    property string dateFormat: "dddd d MMMM"
    property string name: ""

    SystemClock {
        id: clock
        precision: root.seconds || root.layout === "analog" ? SystemClock.Seconds : SystemClock.Minutes
    }
    readonly property bool h24: hours === "24" || (hours === "bar" && Theme.clock24h)
    readonly property string time: clock.date.toLocaleString(Theme.locale, (h24 ? "HH:mm" : "h:mm") + (seconds ? ":ss" : "") + (h24 ? "" : " AP"))
    readonly property string date: clock.date.toLocaleString(Theme.locale, dateFormat)
    readonly property string who: name !== "" ? name : (Quickshell.env("USER") || "")
    readonly property string greeting: {
        const h = clock.date.getHours();
        if (Theme.lang === "fr") return h < 5 || h >= 18 ? "Bonsoir" : "Bonjour";
        return h < 5 || h >= 18 ? "Good evening" : h < 12 ? "Good morning" : "Good afternoon";
    }
    // Text height as a share of the widget, under the text size setting.
    function fit(share) {
        return Math.max(8, Math.round(root.innerHeight * share * root.textScale));
    }

    // Digital, minimal and greeting: one line of time, with a line above or below.
    Column {
        visible: root.layout === "digital" || root.layout === "minimal" || root.layout === "greeting"
        anchors.centerIn: parent
        width: parent.width
        spacing: 2
        Text {
            visible: root.layout === "greeting"
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            elide: Text.ElideRight
            text: root.greeting + (root.who !== "" ? ", " + root.who : "")
            color: root.accent
            font.family: Theme.font
            font.pixelSize: root.fit(0.15)
            font.weight: Font.DemiBold
        }
        Text {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: root.time
            color: Theme.fg
            font.family: Theme.font
            font.pixelSize: root.fit(root.layout === "minimal" ? 0.62 : root.layout === "greeting" ? 0.36 : 0.46)
            font.weight: root.layout === "minimal" ? Font.Light : Font.Bold
            fontSizeMode: Text.HorizontalFit
            minimumPixelSize: 8
        }
        Text {
            visible: root.showDate && root.layout !== "minimal"
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            elide: Text.ElideRight
            text: root.date
            color: Theme.muted
            font.family: Theme.font
            font.pixelSize: root.fit(0.12)
        }
    }

    // Stacked: hours above minutes, large.
    Row {
        visible: root.layout === "stacked"
        anchors.centerIn: parent
        spacing: root.innerWidth * 0.06
        Column {
            anchors.verticalCenter: parent.verticalCenter
            spacing: -root.fit(0.08)
            Text {
                text: clock.date.toLocaleString(Theme.locale, root.h24 ? "HH" : "hh")
                color: Theme.fg
                font.family: Theme.font
                font.pixelSize: root.fit(0.44)
                font.weight: Font.Black
            }
            Text {
                text: clock.date.toLocaleString(Theme.locale, "mm")
                color: root.accent
                font.family: Theme.font
                font.pixelSize: root.fit(0.44)
                font.weight: Font.Black
            }
        }
        Column {
            visible: root.showDate
            anchors.verticalCenter: parent.verticalCenter
            spacing: 4
            Repeater {
                model: root.date.split(" ")
                delegate: Text {
                    required property var modelData
                    required property int index
                    text: modelData
                    color: index === 0 ? root.accent : Theme.muted
                    font.family: Theme.font
                    font.pixelSize: root.fit(0.11)
                    font.weight: index === 0 ? Font.DemiBold : Font.Normal
                }
            }
        }
    }

    // Analog: a dial with hands, the date underneath.
    Item {
        visible: root.layout === "analog"
        anchors.fill: parent
        Canvas {
            id: dial
            readonly property real side: Math.min(parent.width, parent.height - (dateLine.visible ? dateLine.height + 4 : 0))
            width: side
            height: side
            anchors.horizontalCenter: parent.horizontalCenter
            property var now: clock.date
            onNowChanged: requestPaint()
            onPaint: {
                const ctx = getContext("2d");
                const r = width / 2;
                ctx.reset();
                ctx.translate(r, r);
                ctx.strokeStyle = Theme.muted;
                for (let i = 0; i < 12; i++) {
                    const a = i * Math.PI / 6;
                    const long = i % 3 === 0;
                    ctx.lineWidth = long ? Math.max(2, r * 0.05) : Math.max(1, r * 0.025);
                    ctx.beginPath();
                    ctx.moveTo(Math.sin(a) * r * (long ? 0.78 : 0.84), -Math.cos(a) * r * (long ? 0.78 : 0.84));
                    ctx.lineTo(Math.sin(a) * r * 0.94, -Math.cos(a) * r * 0.94);
                    ctx.stroke();
                }
                const d = now;
                const hand = (angle, len, width, color) => {
                    ctx.strokeStyle = color;
                    ctx.lineWidth = width;
                    ctx.lineCap = "round";
                    ctx.beginPath();
                    ctx.moveTo(0, 0);
                    ctx.lineTo(Math.sin(angle) * len, -Math.cos(angle) * len);
                    ctx.stroke();
                };
                const m = d.getMinutes() + d.getSeconds() / 60;
                hand((d.getHours() % 12 + m / 60) * Math.PI / 6, r * 0.5, Math.max(3, r * 0.08), Theme.fg);
                hand(m * Math.PI / 30, r * 0.74, Math.max(2, r * 0.05), Theme.fg);
                if (root.seconds)
                    hand(d.getSeconds() * Math.PI / 30, r * 0.82, Math.max(1, r * 0.02), root.accent);
                ctx.fillStyle = root.accent;
                ctx.beginPath();
                ctx.arc(0, 0, Math.max(3, r * 0.06), 0, 2 * Math.PI);
                ctx.fill();
            }
        }
        Text {
            id: dateLine
            visible: root.showDate
            anchors.bottom: parent.bottom
            anchors.horizontalCenter: parent.horizontalCenter
            text: root.date
            color: Theme.muted
            font.family: Theme.font
            font.pixelSize: root.px(0)
        }
    }
}
