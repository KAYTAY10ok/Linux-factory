// Linux Factory — notes widget, written across or top to bottom.
import QtQuick

Card {
    id: root
    property string title: ""
    property string text: ""
    property string align: "left"
    property bool mono: false
    property bool vertical: false
    readonly property int hAlign: align === "center" ? Text.AlignHCenter : align === "right" ? Text.AlignRight : Text.AlignLeft

    Column {
        visible: !root.vertical
        anchors.fill: parent
        spacing: 8
        Text {
            visible: root.title !== ""
            width: parent.width
            horizontalAlignment: root.hAlign
            elide: Text.ElideRight
            text: root.title
            color: root.accent
            font.family: root.fontFamily
            font.bold: true
            font.pixelSize: root.px(3)
        }
        Text {
            width: parent.width
            // Never negative: a Text laid out at a negative height stays empty.
            height: Math.max(font.pixelSize * 1.5, parent.height - (root.title !== "" ? root.px(3) + 12 : 0))
            clip: true
            horizontalAlignment: root.hAlign
            wrapMode: Text.WordWrap
            elide: Text.ElideRight
            text: root.text
            color: root.fg
            font.family: root.mono ? Theme.monoFont : root.fontFamily
            font.pixelSize: root.px(2)
        }
    }

    // Vertical: the title in big letters, then a column per line of text.
    Row {
        visible: root.vertical
        x: root.align === "center" ? (parent.width - width) / 2 : root.align === "right" ? parent.width - width : 0
        height: parent.height
        spacing: Math.round(root.px(2) * 0.8)
        VerticalText {
            visible: root.title !== ""
            text: root.title
            color: root.accent
            family: root.fontFamily
            bold: true
            // As tall as the widget allows.
            pixelSize: Math.max(8, Math.floor(Math.min(root.innerHeight / Math.max(1, Array.from(root.title).length) / 1.15, root.innerWidth * 0.5) * Math.min(1, root.textScale)))
        }
        VerticalText {
            text: root.text
            color: root.fg
            family: root.mono ? Theme.monoFont : root.fontFamily
            pixelSize: root.px(1)
        }
    }
}
