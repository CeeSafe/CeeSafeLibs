# barcode

Reads the line barcodes of products from a grayscale picture, such as a camera frame: EAN-13 and UPC-A, EAN-8, UPC-E,
Code 128, Code 39 and ITF-14. For QR codes see [`qrcode`](../qrcode).

```cee
// A camera frame's luminance (Android's Y plane), `stride` bytes from one row to the next.
match (BarcodeReader.read(luminance, width, height, stride)) {
    Some(code) => use(code.text.view()),   // and code.kind
    null => {},                             // no barcode there, or not readable
}
```

- The code may lie along the picture or across it, either way up, and a little askew (7 degrees is tested; the limit is
  where no line crosses the whole code).
- It is read where a person aims: across the middle third, within the middle half of the rows and columns. Of two
  codes, the one nearer the middle is given.
- A UPC-A code's text is its EAN-13 form, 13 digits with a 0 first, as Apple's AVFoundation gives it. A UPC-E's is its 8
  digits. Only 14 digits of Interleaved 2 of 5 are read, those on cartons: part of a longer code would look like a
  shorter one.
- **A text is given only when several lines of the picture agree on it**: two for EAN-13, Code 128 and ITF-14, which
  have check digits; three for EAN-8, UPC-E and Code 39, which are short or have none.

The picture's lines are cut where the brightness crosses the middle between the darkest and lightest nearby, so a shadow
does no harm, and the widths between are measured to a sixteenth of a pixel. Codes read down to about 2 pixels a module
when sharp. A 1280 by 720 frame without a code, the slowest, takes about 2.6 ms on an Apple M1.

The tests (`ceesafec test`) draw codes whose bars come from another encoder, python-barcode, and read them back: at
several sizes, turned every way, blurred, shaded and noisy; cut off and with a wrong check digit nothing is read. Apple's
Vision reads the same texts from the same bars (checked by hand, 2026-12-16).
