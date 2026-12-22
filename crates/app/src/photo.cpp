// Photos for the project (K-61, D-80): Qt reads and writes them, so no crate is needed.

#include "klappe-app/src/photo.h"

#include <QtCore/QBuffer>
#include <QtGui/QColorSpace>
#include <QtGui/QImage>
#include <QtGui/QImageReader>
#include <QtGui/QPainter>

namespace klappe {

rust::Vec<std::uint8_t> shrinkPhoto(rust::Str path, std::int32_t maxEdge, std::int32_t quality) {
    rust::Vec<std::uint8_t> out;

    QImageReader reader(QString::fromUtf8(path.data(), static_cast<qsizetype>(path.size())));
    reader.setDecideFormatFromContent(true);
    reader.setAutoTransform(true);
    // Made small while it is read: whole, Qt refuses a JPEG of more than 67 megapixels.
    const QSize size = reader.size();
    if (qMax(size.width(), size.height()) > maxEdge) {
        reader.setScaledSize(size.scaled(maxEdge, maxEdge, Qt::KeepAspectRatio));
    }
    QImage image = reader.read();
    if (image.isNull()) {
        return out;
    }

    if (image.colorSpace().isValid()) {
        image.convertToColorSpace(QColorSpace(QColorSpace::SRgb));
    }
    if (qMax(image.width(), image.height()) > maxEdge) {
        image = image.scaled(maxEdge, maxEdge, Qt::KeepAspectRatio, Qt::SmoothTransformation);
    }

    // Painted onto a new image: texts, colour profile and the rest of the file stay behind.
    QImage clean(image.size(), QImage::Format_RGB32);
    clean.fill(Qt::white);
    {
        QPainter painter(&clean);
        painter.drawImage(clean.rect(), image);
    }

    QByteArray bytes;
    QBuffer buffer(&bytes);
    buffer.open(QIODevice::WriteOnly);
    if (!clean.save(&buffer, "JPEG", quality)) {
        return out;
    }

    out.reserve(static_cast<std::size_t>(bytes.size()));
    for (const char byte : bytes) {
        out.push_back(static_cast<std::uint8_t>(byte));
    }
    return out;
}

}
