"""Protect credential detection without using real secrets."""
import io
import unittest
import zipfile

from export_sanitized_source import findings


class SourceExportTests(unittest.TestCase):
    def test_known_key_in_compressed_document_is_reported_without_value(self):
        key = b'example-secret-for-test-only'
        stream = io.BytesIO()
        with zipfile.ZipFile(stream, 'w', zipfile.ZIP_DEFLATED) as archive:
            archive.writestr('word/document.xml', key)
        result = findings(stream.getvalue(), 'guide.docx', {key})
        self.assertEqual(result, ['guide.docx::word/document.xml: known local key'])

    def test_populated_radio_key_is_rejected(self):
        value = b'0123456789abcdef' * 2
        self.assertTrue(findings(b'AppKey = ' + value, 'config', set()))
        self.assertTrue(findings(b'AppKey = ' + b'-'.join(value[i:i+2] for i in range(0, 32, 2)), 'config', set()))

    def test_empty_template_and_normal_document_are_allowed(self):
        self.assertEqual(findings(b'AppKey =\nUse the operator guide.', 'guide', set()), [])


if __name__ == '__main__':
    unittest.main()
