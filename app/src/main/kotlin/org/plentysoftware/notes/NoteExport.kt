package org.plentysoftware.notes

import android.content.Context
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Rect
import android.graphics.pdf.PdfDocument
import android.os.Bundle
import android.os.CancellationSignal
import android.os.ParcelFileDescriptor
import android.print.PageRange
import android.print.PrintAttributes
import android.print.PrintDocumentAdapter
import android.print.PrintDocumentInfo
import android.text.Layout
import android.text.StaticLayout
import android.text.TextPaint
import io.noties.markwon.Markwon
import io.noties.markwon.ext.strikethrough.StrikethroughPlugin
import io.noties.markwon.ext.tables.TablePlugin
import io.noties.markwon.ext.tasklist.TaskListPlugin
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.FileOutputStream
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream

/**
 * A note out of the app, the way you pick: Markdown (.md, the note as it is: with its photos it's a .zip of the
 * note and its .attachments folder), plain text (.txt, the marks taken out), a PDF (formatted, with its photos),
 * or printed. A locked note goes out unlocked: the app says so first.
 */
object NoteExport {
    enum class Format(val ext: String, val mime: String) {
        MARKDOWN("md", "text/markdown"),
        TEXT("txt", "text/plain"),
        PDF("pdf", "application/pdf"),
    }

    class Out(val name: String, val mime: String, val bytes: ByteArray)

    /** A file name from a note's title, safe everywhere. */
    fun fileName(title: String, ext: String) = NoteStore.fileName(title).removeSuffix(".md") + "." + ext

    /**
     * The note as a file. [text] is its text (opened, if it's locked); [files] reads one of its photos or files
     * (opened too). Call from a background thread.
     */
    fun make(context: Context, format: Format, title: String, text: String, files: (String) -> ByteArray?): Out = when (format) {
        Format.MARKDOWN -> {
            val linked = NoteFiles.linked(text)
            if (linked.isEmpty()) {
                Out(fileName(title, "md"), "text/markdown", text.toByteArray())
            } else {
                // the note and its files together, laid out the same, so the links still work once it's unzipped
                val out = ByteArrayOutputStream()
                ZipOutputStream(out).use { zip ->
                    zip.putNextEntry(ZipEntry(fileName(title, "md")))
                    zip.write(text.toByteArray())
                    zip.closeEntry()
                    for (name in linked) {
                        val bytes = files(name) ?: continue
                        zip.putNextEntry(ZipEntry("${NoteFiles.DIR}/$name"))
                        zip.write(bytes)
                        zip.closeEntry()
                    }
                }
                Out(fileName(title, "zip"), "application/zip", out.toByteArray())
            }
        }
        Format.TEXT -> Out(fileName(title, "txt"), "text/plain", (title + "\n\n" + plain(text)).toByteArray())
        Format.PDF -> {
            val f = File(context.cacheDir, "export.pdf")
            pdf(context, title, text, files, f)
            Out(fileName(title, "pdf"), "application/pdf", f.readBytes().also { f.delete() })
        }
    }

    /** Markdown made plain: no #, **, links as "words (address)", checkboxes as ☐ and ☑, photos as [photo: name]. */
    fun plain(text: String): String = text.lineSequence().joinToString("\n") { raw ->
        var l = raw
        l = l.replace(Regex("^(\\s*)[-*+] \\[ \\] "), "$1☐ ").replace(Regex("^(\\s*)[-*+] \\[[xX]\\] "), "$1☑ ")
        l = l.replace(Regex("^(\\s*)[-*+] "), "$1• ")
        l = l.replace(Regex("^#{1,6}\\s+"), "").replace(Regex("^>\\s?"), "")
        l = l.replace(Regex("!\\[([^\\]]*)]\\(([^)]*)\\)")) { m -> "[" + (m.groupValues[1].ifEmpty { m.groupValues[2].substringAfterLast('/') }) + "]" }
        l = l.replace(Regex("\\[([^\\]]*)]\\(([^)]*)\\)")) { m ->
            val url = m.groupValues[2]
            if (url.startsWith(NoteFiles.DIR)) m.groupValues[1] else "${m.groupValues[1]} ($url)"
        }
        l = l.replace(Regex("(\\*\\*|__)(.+?)\\1"), "$2").replace(Regex("(?<![\\w*])[*_](\\S(?:.*?\\S)?)[*_](?![\\w*])"), "$1")
        l = l.replace(Regex("~~(.+?)~~"), "$1").replace(Regex("`([^`]*)`"), "$1")
        if (l.matches(Regex("^\\s*(-{3,}|\\*{3,}|_{3,})\\s*$"))) "———" else if (l.matches(Regex("^\\s*\\|?\\s*:?-{3,}.*"))) "" else l
    }.replace(Regex("\n{3,}"), "\n\n").trim()

    // ------------------------------------------------------------------ PDF

    /** A4, in points. */
    private const val PAGE_W = 595
    private const val PAGE_H = 842
    private const val MARGIN = 48

    /**
     * The note formatted (as the formatted view shows it) on A4 pages, its photos in place, page numbers at the foot.
     * Laid out at the phone's own pixel size, then drawn smaller, so the formatting looks the same as on screen.
     */
    fun pdf(context: Context, title: String, text: String, files: (String) -> ByteArray?, to: File) {
        val px = context.resources.displayMetrics.density * 160f / 72f // phone pixels per point
        val w = ((PAGE_W - MARGIN * 2) * px).toInt()
        val h = ((PAGE_H - MARGIN * 2 - 16) * px).toInt()
        val markwon = Markwon.builder(context)
            .usePlugin(StrikethroughPlugin.create())
            .usePlugin(TablePlugin.create(context))
            .usePlugin(TaskListPlugin.create(context))
            .build()
        val paint = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
            color = Color.BLACK
            textSize = 11f * px
        }
        val doc = PdfDocument()
        var pageNo = 0
        var page: PdfDocument.Page? = null
        var y = 0
        fun canvas(): Canvas = page!!.canvas
        fun newPage() {
            page?.let { finish(doc, it, pageNo, px) }
            pageNo++
            page = doc.startPage(PdfDocument.PageInfo.Builder(PAGE_W, PAGE_H, pageNo).create())
            canvas().translate(MARGIN.toFloat(), MARGIN.toFloat())
            canvas().scale(1f / px, 1f / px)
            y = 0
        }

        fun layout(s: CharSequence, p: TextPaint): StaticLayout =
            StaticLayout.Builder.obtain(s, 0, s.length, p, w).setAlignment(Layout.Alignment.ALIGN_NORMAL).setLineSpacing(0f, 1.15f).setIncludePad(true).build()

        fun drawText(s: CharSequence, p: TextPaint) {
            val l = layout(s, p)
            var line = 0
            while (line < l.lineCount) {
                if (page == null || y + l.getLineBottom(line) - l.getLineTop(line) > h) newPage()
                // as many lines as fit on this page
                var last = line
                while (last + 1 < l.lineCount && y + l.getLineBottom(last + 1) - l.getLineTop(line) <= h) last++
                val c = canvas()
                c.save()
                c.translate(0f, (y - l.getLineTop(line)).toFloat())
                c.clipRect(0, l.getLineTop(line), w, l.getLineBottom(last))
                l.draw(c)
                c.restore()
                y += l.getLineBottom(last) - l.getLineTop(line)
                line = last + 1
            }
        }

        fun drawImage(name: String) {
            val bytes = files(name) ?: return
            val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)
            if (bounds.outWidth <= 0) return
            var sample = 1
            while (bounds.outWidth / (sample * 2) >= w) sample *= 2
            val bmp = BitmapFactory.decodeByteArray(bytes, 0, bytes.size, BitmapFactory.Options().apply { inSampleSize = sample }) ?: return
            val scale = minOf(w.toFloat() / bmp.width, h * 0.8f / bmp.height, px * 2f)
            val dw = (bmp.width * scale).toInt()
            val dh = (bmp.height * scale).toInt()
            if (page == null || y + dh > h) newPage()
            canvas().drawBitmap(bmp, null, Rect(0, y, dw, y + dh), Paint(Paint.FILTER_BITMAP_FLAG))
            bmp.recycle()
            y += dh + (8 * px).toInt()
        }

        val titlePaint = TextPaint(paint).apply {
            textSize = 20f * px
            isFakeBoldText = true
        }
        newPage()
        drawText(title, titlePaint)
        y += (10 * px).toInt()
        // text between photos goes through Markwon; a photo on a line of its own is drawn as a picture
        val chunk = StringBuilder()
        fun flush() {
            if (chunk.isBlank()) {
                chunk.clear()
                return
            }
            drawText(markwon.toMarkdown(chunk.toString()), paint)
            y += (6 * px).toInt()
            chunk.clear()
        }
        val image = Regex("!\\[[^\\]]*]\\(\\.attachments/([^)\\s]+)\\)")
        for (line in text.lines()) {
            val found = image.findAll(line).toList()
            if (found.isEmpty()) {
                chunk.append(line).append('\n')
                continue
            }
            val rest = line.replace(image, "").trim()
            if (rest.isNotEmpty()) chunk.append(rest).append('\n')
            flush()
            found.forEach { drawImage(it.groupValues[1]) }
        }
        flush()
        page?.let { finish(doc, it, pageNo, px) }
        FileOutputStream(to).use { doc.writeTo(it) }
        doc.close()
    }

    private fun finish(doc: PdfDocument, page: PdfDocument.Page, number: Int, px: Float) {
        // the page number, small, at the foot (drawn in points: undo the scale first)
        val c = page.canvas
        c.save()
        c.scale(px, px)
        c.translate(-MARGIN.toFloat(), -MARGIN.toFloat())
        val p = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = Color.GRAY
            textSize = 8f
            textAlign = Paint.Align.CENTER
        }
        c.drawText(number.toString(), PAGE_W / 2f, PAGE_H - 20f, p)
        c.restore()
        doc.finishPage(page)
    }

    /** Printing: Android's print screen with the note's PDF (which can also be saved as a PDF from there). */
    class PrintAdapter(private val name: String, private val pdf: File) : PrintDocumentAdapter() {
        override fun onLayout(old: PrintAttributes?, new: PrintAttributes?, cancel: CancellationSignal?, callback: LayoutResultCallback, extras: Bundle?) {
            if (cancel?.isCanceled == true) return callback.onLayoutCancelled()
            callback.onLayoutFinished(PrintDocumentInfo.Builder(name).setContentType(PrintDocumentInfo.CONTENT_TYPE_DOCUMENT).build(), true)
        }

        override fun onWrite(pages: Array<out PageRange>?, destination: ParcelFileDescriptor, cancel: CancellationSignal?, callback: WriteResultCallback) {
            try {
                pdf.inputStream().use { input -> FileOutputStream(destination.fileDescriptor).use { input.copyTo(it) } }
                callback.onWriteFinished(arrayOf(PageRange.ALL_PAGES))
            } catch (e: Exception) {
                callback.onWriteFailed(e.message)
            }
        }

        override fun onFinish() {
            pdf.delete()
        }
    }
}
