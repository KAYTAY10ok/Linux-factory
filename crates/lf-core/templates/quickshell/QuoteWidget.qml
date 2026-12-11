// Linux Factory — quote widget; more quotes take turns.
import QtQuick

Card {
    id: root
    property string text: ""
    property string author: ""
    property string more: ""
    property int everyMin: 60
    property string align: "left"
    readonly property int hAlign: align === "center" ? Text.AlignHCenter : align === "right" ? Text.AlignRight : Text.AlignLeft

    // Every quote: { text, author }. "text — author" lines in `more`.
    readonly property var quotes: {
        const out = root.text !== "" ? [{ text: root.text, author: root.author }] : [];
        for (const line of root.more.split("\n")) {
            const l = line.trim();
            if (l === "") continue;
            const cut = l.lastIndexOf(" — ");
            out.push(cut > 0 ? { text: l.slice(0, cut).trim(), author: l.slice(cut + 3).trim() } : { text: l, author: "" });
        }
        return out;
    }
    property int index: 0
    readonly property var quote: quotes.length > 0 ? quotes[index % quotes.length] : { text: "", author: "" }
    Timer {
        interval: Math.max(1, root.everyMin) * 60000
        repeat: true
        running: root.quotes.length > 1
        onTriggered: fade.restart()
    }
    SequentialAnimation {
        id: fade
        NumberAnimation { target: body; property: "opacity"; to: 0; duration: 400 }
        ScriptAction { script: root.index = (root.index + 1) % Math.max(1, root.quotes.length) }
        NumberAnimation { target: body; property: "opacity"; to: 1; duration: 400 }
    }

    Column {
        id: body
        anchors.verticalCenter: parent.verticalCenter
        width: parent.width
        spacing: 8
        Text {
            width: parent.width
            horizontalAlignment: root.hAlign
            wrapMode: Text.WordWrap
            text: "“" + root.quote.text + "”"
            color: Theme.fg
            font.family: Theme.font
            font.italic: true
            font.pixelSize: root.px(4)
        }
        Text {
            visible: root.quote.author !== ""
            width: parent.width
            horizontalAlignment: root.hAlign
            text: "— " + root.quote.author
            color: root.accent
            font.family: Theme.font
            font.pixelSize: root.px(1)
        }
    }
}
