/*
 * A small Qt 6 program for the hidden-KWin input method test.
 * Built at test time with `pkg-config Qt6Widgets Qt6DBus`:
 *   - `field <file>`: a text field that writes its preedit and committed text to <file>;
 *   - `properties`: prints KWin's org.kde.kwin.VirtualKeyboard properties;
 *   - `fcitx-activate`: activates fcitx over its D-Bus controller;
 *   - `fcitx-current`: prints the current input method name;
 *   - `windows <script> <file>`: loads a KWin script that reports window geometry back over D-Bus;
 *   - `screenshot <file>`: captures the workspace through org.kde.KWin.ScreenShot2 as a PNG.
 */
#include <QApplication>
#include <QDBusArgument>
#include <QDBusConnection>
#include <QDBusInterface>
#include <QDBusMessage>
#include <QDBusReply>
#include <QDBusUnixFileDescriptor>
#include <QDBusVirtualObject>
#include <QEventLoop>
#include <QFile>
#include <QImage>
#include <QGuiApplication>
#include <QInputMethod>
#include <QInputMethodEvent>
#include <QLineEdit>
#include <QTextStream>
#include <QTimer>
#include <fcntl.h>
#include <unistd.h>

// The text field writes one event per line to the output file so the test can poll it.
class ProbeField : public QLineEdit {
public:
    explicit ProbeField(const QString &outputPath) : outputPath_(outputPath) {
        connect(this, &QLineEdit::textChanged, this, [this](const QString &text) {
            writeLine(QStringLiteral("text"), text);
        });
    }
protected:
    void inputMethodEvent(QInputMethodEvent *event) override {
        QString preedit = event->preeditString();
        QString commit = event->commitString();
        QLineEdit::inputMethodEvent(event);
        QRectF caret = QGuiApplication::inputMethod()->cursorRectangle();
        QFile file(outputPath_);
        if (file.open(QIODevice::WriteOnly | QIODevice::Append | QIODevice::Unbuffered)) {
            QTextStream out(&file);
            out << "ime\t" << preedit << '\t' << commit << '\t'
                << caret.x() << '\t' << caret.y() << '\t'
                << caret.width() << '\t' << caret.height() << '\n';
            out.flush();
        }
    }
private:
    void writeLine(const QString &kind, const QString &value) {
        QFile file(outputPath_);
        if (file.open(QIODevice::WriteOnly | QIODevice::Append | QIODevice::Unbuffered)) {
            QTextStream out(&file);
            out << kind << '\t' << value << '\n';
            out.flush();
        }
    }
    QString outputPath_;
};

// Receives the JSON-like text KWin's script sends through callDBus.
class ReportObject : public QDBusVirtualObject {
public:
    ReportObject(const QString &outputPath, QEventLoop *loop)
        : outputPath_(outputPath), loop_(loop) {}
    QString introspect(const QString &path) const override {
        Q_UNUSED(path);
        return QStringLiteral(
            "<interface name=\"dev.monochromatic.HiddenKwinWindows\">"
            "<method name=\"Report\"><arg type=\"s\" direction=\"in\"/></method>"
            "</interface>");
    }
    bool handleMessage(const QDBusMessage &message, const QDBusConnection &connection) override {
        Q_UNUSED(connection);
        if (message.interface() != QStringLiteral("dev.monochromatic.HiddenKwinWindows")
            || message.member() != QStringLiteral("Report")) {
            return false;
        }
        QFile file(outputPath_);
        if (file.open(QIODevice::WriteOnly | QIODevice::Truncate)) {
            QTextStream out(&file);
            out << message.arguments().value(0).toString() << '\n';
            out.flush();
        }
        loop_->quit();
        return true;
    }
private:
    QString outputPath_;
    QEventLoop *loop_;
};

static int printProperties() {
    QDBusInterface iface(QStringLiteral("org.kde.KWin"),
                         QStringLiteral("/VirtualKeyboard"),
                         QStringLiteral("org.kde.kwin.VirtualKeyboard"),
                         QDBusConnection::sessionBus());
    QTextStream out(stdout);
    out << "active=" << iface.property("active").toString() << '\n';
    out << "activeClientSupportsTextInput=" << iface.property("activeClientSupportsTextInput").toString() << '\n';
    out << "available=" << iface.property("available").toString() << '\n';
    out << "mode=" << iface.property("mode").toString() << '\n';
    out << "visible=" << iface.property("visible").toString() << '\n';
    out.flush();
    return 0;
}

static int callFcitx(const QString &method) {
    QDBusInterface iface(QStringLiteral("org.fcitx.Fcitx5"),
                         QStringLiteral("/controller"),
                         QStringLiteral("org.fcitx.Fcitx.Controller1"),
                         QDBusConnection::sessionBus());
    QDBusMessage reply = iface.call(method);
    if (reply.type() == QDBusMessage::ErrorMessage) {
        QTextStream(stderr) << "fcitx call failed: " << reply.errorMessage() << '\n';
        return 1;
    }
    if (method == QStringLiteral("CurrentInputMethod")) {
        QTextStream out(stdout);
        out << reply.arguments().value(0).toString() << '\n';
        out.flush();
    }
    return 0;
}

static int reportWindows(const QString &scriptPath, const QString &outputPath) {
    QDBusConnection bus = QDBusConnection::sessionBus();
    QEventLoop loop;
    ReportObject reporter(outputPath, &loop);
    if (!bus.registerService(QStringLiteral("dev.monochromatic.HiddenKwinWindows"))) {
        QTextStream(stderr) << "could not own the report service\n";
        return 1;
    }
    if (!bus.registerVirtualObject(QStringLiteral("/HiddenKwinWindows"), &reporter,
                                   QDBusConnection::SingleNode)) {
        QTextStream(stderr) << "could not register the report object\n";
        return 1;
    }
    QDBusInterface scripting(QStringLiteral("org.kde.KWin"),
                             QStringLiteral("/Scripting"),
                             QStringLiteral("org.kde.kwin.Scripting"),
                             bus);
    QDBusMessage loadReply = scripting.call(QStringLiteral("loadScript"),
                                            scriptPath,
                                            QStringLiteral("monochromatic-window-report"));
    int id = loadReply.arguments().value(0).toInt();
    QDBusInterface script(QStringLiteral("org.kde.KWin"),
                          QStringLiteral("/Scripting/Script%1").arg(id),
                          QStringLiteral("org.kde.kwin.Script"),
                          bus);
    script.call(QStringLiteral("run"));
    QTimer timeout;
    timeout.setSingleShot(true);
    QObject::connect(&timeout, &QTimer::timeout, &loop, &QEventLoop::quit);
    timeout.start(10000);
    loop.exec();
    return 0;
}

static int takeScreenshot(const QString &outputPath) {
    int fds[2];
    if (pipe2(fds, O_CLOEXEC) != 0) {
        QTextStream(stderr) << "could not make a pipe\n";
        return 1;
    }
    QDBusUnixFileDescriptor descriptor(fds[1]);
    close(fds[1]);
    QVariantMap options;
    options.insert(QStringLiteral("include-cursor"), false);
    options.insert(QStringLiteral("include-decoration"), false);
    options.insert(QStringLiteral("include-shadow"), false);
    options.insert(QStringLiteral("native-resolution"), true);
    options.insert(QStringLiteral("hide-caller-windows"), true);
    QDBusMessage call = QDBusMessage::createMethodCall(
        QStringLiteral("org.kde.KWin.ScreenShot2"),
        QStringLiteral("/org/kde/KWin/ScreenShot2"),
        QStringLiteral("org.kde.KWin.ScreenShot2"),
        QStringLiteral("CaptureWorkspace"));
    call << options << QVariant::fromValue(descriptor);
    QDBusConnection bus = QDBusConnection::sessionBus();
    QDBusMessage reply = bus.call(call, QDBus::Block, 10000);
    if (reply.type() == QDBusMessage::ErrorMessage) {
        QTextStream(stderr) << "screenshot failed: " << reply.errorMessage() << '\n';
        close(fds[0]);
        return 1;
    }
    QVariantMap results = qdbus_cast<QVariantMap>(reply.arguments().value(0));
    const int width = results.value(QStringLiteral("width")).toInt();
    const int height = results.value(QStringLiteral("height")).toInt();
    const int stride = results.value(QStringLiteral("stride")).toInt();
    const int format = results.value(QStringLiteral("format")).toInt();
    const int expected = stride * height;
    QByteArray raw;
    raw.reserve(expected);
    while (raw.size() < expected) {
        char buffer[65536];
        ssize_t got = read(fds[0], buffer, sizeof(buffer));
        if (got <= 0) {
            break;
        }
        raw.append(buffer, int(got));
    }
    close(fds[0]);
    if (raw.size() != expected) {
        QTextStream(stderr) << "short screenshot: " << raw.size() << " of " << expected << '\n';
        return 1;
    }
    QImage image(reinterpret_cast<const uchar *>(raw.constData()),
                 width,
                 height,
                 stride,
                 static_cast<QImage::Format>(format));
    QImage copy = image.copy();
    if (!copy.save(outputPath, "PNG")) {
        QTextStream(stderr) << "could not save screenshot to " << outputPath << '\n';
        return 1;
    }
    QTextStream out(stdout);
    out << "width=" << width << " height=" << height << " stride=" << stride
        << " format=" << format << " scale=" << results.value(QStringLiteral("scale")).toDouble() << '\n';
    out.flush();
    return 0;
}

int main(int argc, char **argv) {
    if (argc >= 2 && QString::fromLocal8Bit(argv[1]) == QStringLiteral("properties")) {
        QCoreApplication core(argc, argv);
        return printProperties();
    }
    if (argc >= 2 && QString::fromLocal8Bit(argv[1]) == QStringLiteral("fcitx-activate")) {
        QCoreApplication core(argc, argv);
        return callFcitx(QStringLiteral("Activate"));
    }
    if (argc >= 2 && QString::fromLocal8Bit(argv[1]) == QStringLiteral("fcitx-current")) {
        QCoreApplication core(argc, argv);
        return callFcitx(QStringLiteral("CurrentInputMethod"));
    }
    if (argc >= 3 && QString::fromLocal8Bit(argv[1]) == QStringLiteral("field")) {
        QString output = QString::fromLocal8Bit(argv[2]);
        QApplication app(argc, argv);
        ProbeField field(output);
        field.setWindowTitle(QStringLiteral("IME probe"));
        field.resize(400, 80);
        field.show();
        field.setFocus(Qt::OtherFocusReason);
        return app.exec();
    }
    if (argc >= 4 && QString::fromLocal8Bit(argv[1]) == QStringLiteral("windows")) {
        QCoreApplication core(argc, argv);
        return reportWindows(QString::fromLocal8Bit(argv[2]), QString::fromLocal8Bit(argv[3]));
    }
    if (argc >= 3 && QString::fromLocal8Bit(argv[1]) == QStringLiteral("screenshot")) {
        QCoreApplication core(argc, argv);
        return takeScreenshot(QString::fromLocal8Bit(argv[2]));
    }
    QTextStream(stderr) << "usage: ime_probe field <out> | properties | fcitx-activate | fcitx-current | windows <script> <out> | screenshot <png>\n";
    return 2;
}
