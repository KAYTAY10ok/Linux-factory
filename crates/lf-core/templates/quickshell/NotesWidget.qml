// Linux Factory — notes widget.
import QtQuick

Card {
    id: root
    property string title: ""
    property string text: ""
    property string align: "left"
    property bool mono: false
    readonly property int hAlign: align === "center" ? Text.AlignHCenter : align === "right" ? Text.AlignRight : Text.AlignLeft

    Column {
        anchors.fill: parent
        spacing: 8
        Text {
            visible: root.title !== ""
            width: parent.width
            horizontalAlignment: root.hAlign
            elide: Text.ElideRight
            text: root.title
            color: root.accent
            font.family: Theme.font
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
            color: Theme.fg
            font.family: root.mono ? Theme.monoFont : Theme.font
            font.pixelSize: root.px(2)
        }
    }
}
