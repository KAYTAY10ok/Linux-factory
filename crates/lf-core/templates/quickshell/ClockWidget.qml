// Linux Factory — clock widget: digital, stacked, analog, minimal, greeting,
// pixel (a dot-matrix display), a big date or seven-segment digits.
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
    // The hour on two digits; "hh" alone would count to 23.
    readonly property string hour2: {
        const h = clock.date.getHours();
        return String(h24 ? h : (h + 11) % 12 + 1).padStart(2, "0");
    }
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
            font.family: root.fontFamily
            font.pixelSize: root.fit(0.15)
            font.weight: Font.DemiBold
        }
        Text {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: root.time
            color: root.fg
            font.family: root.fontFamily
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
            color: root.muted
            font.family: root.fontFamily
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
                text: root.hour2
                color: root.fg
                font.family: root.fontFamily
                font.pixelSize: root.fit(0.44)
                font.weight: Font.Black
            }
            Text {
                text: clock.date.toLocaleString(Theme.locale, "mm")
                color: root.accent
                font.family: root.fontFamily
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
                    color: index === 0 ? root.accent : root.muted
                    font.family: root.fontFamily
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
                ctx.strokeStyle = root.muted;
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
                hand((d.getHours() % 12 + m / 60) * Math.PI / 6, r * 0.5, Math.max(3, r * 0.08), root.fg);
                hand(m * Math.PI / 30, r * 0.74, Math.max(2, r * 0.05), root.fg);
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
            color: root.muted
            font.family: root.fontFamily
            font.pixelSize: root.px(0)
        }
    }

    // Pixel: a 5×7 dot-matrix display, the unlit dots faintly visible.
    readonly property var glyphs: ({
        "0": ["01110", "10001", "10011", "10101", "11001", "10001", "01110"],
        "1": ["00100", "01100", "00100", "00100", "00100", "00100", "01110"],
        "2": ["01110", "10001", "00001", "00010", "00100", "01000", "11111"],
        "3": ["11110", "00001", "00001", "01110", "00001", "00001", "11110"],
        "4": ["00010", "00110", "01010", "10010", "11111", "00010", "00010"],
        "5": ["11111", "10000", "11110", "00001", "00001", "10001", "01110"],
        "6": ["00110", "01000", "10000", "11110", "10001", "10001", "01110"],
        "7": ["11111", "00001", "00010", "00100", "01000", "01000", "01000"],
        "8": ["01110", "10001", "10001", "01110", "10001", "10001", "01110"],
        "9": ["01110", "10001", "10001", "01111", "00001", "00010", "01100"],
        ":": ["0", "0", "1", "0", "1", "0", "0"],
        " ": ["00", "00", "00", "00", "00", "00", "00"],
        "A": ["01110", "10001", "10001", "11111", "10001", "10001", "10001"],
        "P": ["11110", "10001", "10001", "11110", "10000", "10000", "10000"],
        "M": ["10001", "11011", "10101", "10101", "10001", "10001", "10001"]
    })
    readonly property var pixelChars: layout === "pixel" ? Array.from(time.toUpperCase()).filter(ch => glyphs[ch] !== undefined) : []
    readonly property int pixelCols: pixelChars.reduce((n, ch) => n + glyphs[ch][0].length + 1, -1)
    readonly property real dot: Math.max(2, Math.floor(Math.min(innerWidth / Math.max(1, pixelCols), innerHeight * (showDate ? 0.7 : 1) / 7)))

    Column {
        visible: root.layout === "pixel"
        anchors.centerIn: parent
        spacing: root.dot
        Row {
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: root.dot
            Repeater {
                model: root.pixelChars
                delegate: Grid {
                    id: glyph
                    required property var modelData
                    readonly property var rows: root.glyphs[modelData]
                    columns: rows[0].length
                    Repeater {
                        model: glyph.rows.length * glyph.columns
                        delegate: Item {
                            required property int index
                            readonly property bool lit: glyph.rows[Math.floor(index / glyph.columns)][index % glyph.columns] === "1"
                            width: root.dot
                            height: root.dot
                            Rectangle {
                                anchors.fill: parent
                                anchors.margins: Math.max(0.5, root.dot * 0.08)
                                radius: root.dot * 0.12
                                color: parent.lit ? root.fg : Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.07)
                            }
                        }
                    }
                }
            }
        }
        Text {
            visible: root.showDate
            width: root.innerWidth
            horizontalAlignment: Text.AlignHCenter
            elide: Text.ElideRight
            text: root.date
            color: root.muted
            font.family: root.fontFamily
            font.pixelSize: Math.max(8, Math.round(Math.min(root.dot * 1.5, root.innerHeight * 0.13) * root.textScale))
            font.letterSpacing: root.dot * 0.15
        }
    }

    // Big date: the day's number, the month in capitals and the weekday beside it.
    Row {
        visible: root.layout === "date"
        anchors.centerIn: parent
        spacing: Math.round(root.innerWidth * 0.04)
        Text {
            id: dayNumber
            anchors.verticalCenter: parent.verticalCenter
            text: clock.date.toLocaleString(Theme.locale, "d")
            color: root.fg
            font.family: root.fontFamily
            font.pixelSize: root.fit(0.78)
            font.weight: Font.Light
        }
        Column {
            anchors.verticalCenter: parent.verticalCenter
            spacing: 2
            Text {
                text: clock.date.toLocaleString(Theme.locale, "MMMM").toUpperCase()
                color: root.accent
                font.family: root.fontFamily
                font.pixelSize: root.fit(0.15)
                font.weight: Font.DemiBold
                font.letterSpacing: root.fit(0.15) * 0.18
            }
            Text {
                text: clock.date.toLocaleString(Theme.locale, "dddd")
                color: root.muted
                font.family: root.fontFamily
                font.pixelSize: root.fit(0.11)
            }
        }
    }

    // Segments: seven-segment digits (segments a to g), the unlit ones faintly
    // visible; hours, minutes and seconds apart.
    readonly property var segmentMap: ["1111110", "0110000", "1101101", "1111001", "0110011", "1011011", "1011111", "1110000", "1111111", "1111011"]
    readonly property var segGroups: layout !== "segments" ? []
        : [hour2, clock.date.toLocaleString(Theme.locale, "mm")].concat(seconds ? [clock.date.toLocaleString(Theme.locale, "ss")] : [])
    readonly property real segW: Math.max(6, Math.min(
        innerWidth / (segGroups.length * 2.25 + (segGroups.length - 1) * 0.7 + (h24 ? 0 : 1.4)),
        innerHeight * (showDate ? 0.68 : 0.95) / 1.8))

    Column {
        visible: root.layout === "segments"
        anchors.centerIn: parent
        spacing: root.segW * 0.3
        Row {
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: root.segW * 0.7
            Repeater {
                model: root.segGroups
                delegate: Row {
                    id: group
                    required property string modelData
                    spacing: root.segW * 0.25
                    Repeater {
                        model: group.modelData.split("")
                        delegate: Item {
                            id: digit
                            required property string modelData
                            readonly property string lit: root.segmentMap[parseInt(modelData)] || "0000000"
                            readonly property real t: Math.max(2, root.segW * 0.17)
                            readonly property real g: Math.max(1, t * 0.18)
                            readonly property real half: (height - 3 * t) / 2
                            width: root.segW
                            height: root.segW * 1.8
                            Repeater {
                                model: 7
                                delegate: Rectangle {
                                    required property int index
                                    readonly property bool horizontal: index === 0 || index === 3 || index === 6
                                    x: horizontal ? digit.t + digit.g : index === 1 || index === 2 ? digit.width - digit.t : 0
                                    y: index === 0 ? 0
                                     : index === 6 ? (digit.height - digit.t) / 2
                                     : index === 3 ? digit.height - digit.t
                                     : index === 1 || index === 5 ? digit.t + digit.g
                                     : (digit.height + digit.t) / 2 + digit.g
                                    width: horizontal ? digit.width - 2 * (digit.t + digit.g) : digit.t
                                    height: horizontal ? digit.t : digit.half - 2 * digit.g
                                    radius: digit.t * 0.3
                                    color: digit.lit[index] === "1" ? root.fg : Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.07)
                                }
                            }
                        }
                    }
                }
            }
            Text {
                visible: !root.h24
                y: root.segW * 1.8 - height
                text: clock.date.toLocaleString(Theme.locale, "AP")
                color: root.accent
                font.family: root.fontFamily
                font.pixelSize: Math.max(8, Math.round(root.segW * 0.5))
                font.weight: Font.Bold
            }
        }
        Text {
            visible: root.showDate
            width: root.innerWidth
            horizontalAlignment: Text.AlignHCenter
            elide: Text.ElideRight
            text: root.date
            color: root.muted
            font.family: root.fontFamily
            font.pixelSize: Math.max(8, Math.round(Math.min(root.segW * 0.55, root.innerHeight * 0.13) * root.textScale))
            font.letterSpacing: root.segW * 0.04
        }
    }
}
