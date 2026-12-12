"""Positive and benign negative structural controls for pointer-mismanagement packs."""
from pathlib import Path
import tempfile
import unittest

import query_lab as lab

DEFECT = 'shared-state/pointer-mismanagement'


class PointerMismanagementControlTests(unittest.TestCase):
    def test_every_pointer_pack_has_a_positive_and_benign_negative_control(self):
        controls = {
            'python': (
                'memoryview(data)\n',
                'memoryview(data)',
                'pointer_origin',
                '"memoryview(data)"\n',
            ),
            'go': (
                'package main\nfunc sample() { var p = &value; _ = p }\n',
                '&value',
                'pointer_origin',
                'package main\nfunc sample() { _ = "&value" }\n',
            ),
            'rust': (
                'fn sample() { let _ = &value; }\n',
                '&value',
                'pointer_origin',
                'fn sample() { const VALUE: &str = "&value"; }\n',
            ),
            'javascript': (
                'function sample() { return new DataView(buf); }\n',
                'new DataView(buf)',
                'pointer_origin',
                'function sample() { return "new DataView(buf)"; }\n',
            ),
            'typescript': (
                'function sample() { return new DataView(buf); }\n',
                'new DataView(buf)',
                'pointer_origin',
                'function sample() { return "new DataView(buf)"; }\n',
            ),
        }
        with tempfile.TemporaryDirectory() as temporary:
            for language, (positive, capture, name, negative) in controls.items():
                with self.subTest(language=language):
                    query = lab.HERE / 'queries' / language / DEFECT / 'signals.scm'
                    source = Path(temporary) / ('control' + lab.LANGUAGES[language][0])
                    source.write_text(positive)
                    report = lab.run_query(query, source)
                    start = len(positive[:positive.index(capture)].encode())
                    expected = [{'name': name, 'range': [start, start + len(capture.encode())]}]
                    captures = [
                        c for c in lab.expanded(lab.capture_counts(report['matches']))
                        if not c['name'].startswith('_')
                    ]
                    self.assertCountEqual(captures, expected)
                    source.write_text(negative)
                    self.assertEqual(lab.run_query(query, source)['matches'], [])


if __name__ == '__main__':
    unittest.main()
