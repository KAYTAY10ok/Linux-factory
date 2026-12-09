// Linux Factory — notes / quote widget.
import QtQuick

Card {
    id: root
    property string text: ""
    property string caption: ""
    property bool quote: false

    Column {
        anchors.fill: parent
        anchors.margins: 16
        spacing: 8
        Text {
            width: parent.width
            wrapMode: Text.WordWrap
            text: root.quote ? "“" + root.text + "”" : root.text
            color: Theme.fg
            font.family: Theme.font
            font.italic: root.quote
            font.pixelSize: Theme.fontSize + (root.quote ? 4 : 2)
        }
        Text {
            visible: root.caption !== ""
            text: "— " + root.caption
            color: Theme.accent
            font.family: Theme.font
            font.pixelSize: Theme.fontSize + 1
        }
    }
}
