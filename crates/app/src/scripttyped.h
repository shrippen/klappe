#pragma once

#include <QtCore/QObject>
#include <QtCore/QPointer>
#include <QtCore/QString>
#include <QtQml/qqmlregistration.h>

namespace klappe {

// Tells typing apart from every other change of the screenplay's text (K-25): it watches the
// keys and the input method of the text area and keeps the character they sent last. A paste, a
// drop or an import sends none.
//
//   key "a"  ───┐
//   dead key ───┼──►  take() == "a"   the text area got what was typed
//   Ctrl+V   ──────►  take() == ""
class ScriptTyped : public QObject {
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(QObject* target READ target WRITE setTarget NOTIFY targetChanged)

public:
    explicit ScriptTyped(QObject* parent = nullptr);

    QObject* target() const;
    void setTarget(QObject* target);

    // The character the last key or commit sent, once; empty for none.
    Q_INVOKABLE QString take();

    // Watches only: every event goes on to the target.
    bool eventFilter(QObject* watched, QEvent* event) override;

Q_SIGNALS:
    void targetChanged();

private:
    QPointer<QObject> m_target;
    QString m_typed;
};

}
