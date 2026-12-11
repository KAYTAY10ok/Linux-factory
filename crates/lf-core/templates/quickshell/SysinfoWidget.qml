// Linux Factory — system information, fastfetch style.
import QtQuick
import Quickshell
import Quickshell.Io

Card {
    id: root
    property var lines: ["os", "kernel", "uptime", "packages"]
    property bool logo: true
    property var info: ({})

    function parse(raw) {
        const v = {};
        for (const line of raw.split("\n")) {
            const cut = line.indexOf("=");
            if (cut > 0) v[line.slice(0, cut)] = line.slice(cut + 1).trim();
        }
        root.info = v;
    }
    function uptime(s) {
        const n = Number(s);
        if (!(n > 0)) return "";
        const d = Math.floor(n / 86400), h = Math.floor(n % 86400 / 3600), m = Math.floor(n % 3600 / 60);
        const j = Theme.lang === "fr" ? " j " : " d ";
        return (d > 0 ? d + j : "") + (d > 0 || h > 0 ? h + " h " : "") + m + " min";
    }
    readonly property var names: Theme.lang === "fr"
        ? { os: "Système", kernel: "Noyau", uptime: "Allumé", packages: "Paquets", desktop: "Bureau", shell: "Shell", host: "Machine", user: "Utilisateur" }
        : { os: "OS", kernel: "Kernel", uptime: "Uptime", packages: "Packages", desktop: "Desktop", shell: "Shell", host: "Host", user: "User" }
    function value(key) {
        return key === "uptime" ? uptime(root.info.uptime) : root.info[key] || "…";
    }

    Process {
        id: proc
        command: ["sh", "-c", ". /etc/os-release 2>/dev/null; echo \"os=${PRETTY_NAME:-Linux}\"; echo \"kernel=$(uname -r)\"; "
            + "echo \"uptime=$(cut -d. -f1 /proc/uptime)\"; echo \"host=$(cat /etc/hostname 2>/dev/null || uname -n)\"; "
            + "echo \"user=$USER\"; echo \"shell=${SHELL##*/}\"; echo \"desktop=${XDG_CURRENT_DESKTOP:-Hyprland}\"; "
            + "if command -v pacman >/dev/null; then n=$(pacman -Qq | wc -l); elif command -v dpkg-query >/dev/null; then n=$(dpkg-query -f '.\\n' -W | wc -l); "
            + "elif command -v rpm >/dev/null; then n=$(rpm -qa | wc -l); fi; f=$(flatpak list --app 2>/dev/null | wc -l); "
            + "echo \"packages=${n:-?}$( [ \"${f:-0}\" -gt 0 ] && echo \" + $f flatpak\")\""]
        running: true
        stdout: StdioCollector { id: out; onStreamFinished: root.parse(out.text) }
    }
    Timer { interval: 60000; running: true; repeat: true; onTriggered: proc.running = true }

    Row {
        anchors.fill: parent
        spacing: Math.round(root.innerWidth * 0.05)
        Text {
            id: glyph
            visible: root.logo
            anchors.verticalCenter: parent.verticalCenter
            text: Theme.distroGlyph
            color: root.accent
            font.family: Theme.monoFont
            font.pixelSize: Math.round(Math.min(root.innerHeight * 0.7, root.innerWidth * 0.3) * root.textScale)
        }
        Column {
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width - (glyph.visible ? glyph.width + parent.spacing : 0)
            spacing: 3
            Repeater {
                model: root.lines
                delegate: Row {
                    id: line
                    required property var modelData
                    width: parent.width
                    spacing: 8
                    Text {
                        text: root.names[line.modelData] || line.modelData
                        color: root.accent
                        font.family: Theme.monoFont
                        font.bold: true
                        font.pixelSize: root.px(0)
                    }
                    Text {
                        width: line.width - x
                        elide: Text.ElideRight
                        text: root.value(line.modelData)
                        color: Theme.fg
                        font.family: Theme.monoFont
                        font.pixelSize: root.px(0)
                    }
                }
            }
        }
    }
}
