<div align="center">

<img src="assets/banner.svg" alt="barehttp — خادم ملفات ثابتة عبر HTTP/1.1" width="100%">

# barehttp

```text
████   ███  ████  █████ █   █ █████ █████ ████
█   █ █   █ █   █ █     █   █   █     █   █   █
████  █████ ████  ████  █████   █     █   ████
█   █ █   █ █  █  █     █   █   █     █   █
████  █   █ █   █ █████ █   █   █     █   █
```

**خادم ملفات ثابتة عبر HTTP/1.1 بلغة Rust، دون أي حزمة خارجية أو بيئة تنفيذ غير متزامنة.**

</div>

<p align="center">
  <strong>العربية</strong> · <a href="README.md">English</a>
</p>

<div dir="rtl" align="right">

خادم ملفات ثابتة صغير بلغة Rust، بلا حزم خارجية وبلا بيئة async. يخدم مجلدًا واحدًا
عبر HTTP/1.1، ويرفض حيل المسارات مثل `../`، ويجيب عن الطلبات الشرطية.

مناسب للمعاينة المحلية والتعلّم وقراءة الشيفرة. وغير مناسب للإنترنت العام: لا TLS
ولا اتصالات دائمة ولا تحكم بالوصول.

## التثبيت

```sh
git clone https://github.com/Sifr-Dev/barehttp.git
cd barehttp
cargo build --release --locked
```

الملف التنفيذي هو `./target/release/sifr-serve`، و`cargo install --path .` يضعه
في `PATH`. اسم الحزمة والأمر `sifr-serve`، واسم المستودع barehttp.

## شغّله

```sh
mkdir -p /tmp/webroot
echo '<h1>index</h1>' > /tmp/webroot/index.html
echo 'body { margin: 0 }' > /tmp/webroot/style.css
./target/release/sifr-serve /tmp/webroot --port 8899 &
```

```console
$ ./target/release/sifr-serve /tmp/webroot --port 8899 &
sifr-serve root=/tmp/webroot url=http://127.0.0.1:8899/

$ curl -si localhost:8899/
HTTP/1.1 200 OK
Connection: close
Content-Type: text/html; charset=utf-8
Last-Modified: Wed, 02 Dec 2026 01:40:35 GMT
Cache-Control: no-cache
Content-Length: 15

<h1>index</h1>

$ curl -si localhost:8899/style.css | head -4
HTTP/1.1 200 OK
Connection: close
Content-Type: text/css; charset=utf-8
Last-Modified: Wed, 02 Dec 2026 01:40:35 GMT
```

الوسيط الأول هو المجلد المخدوم، والافتراضي هو المجلد الحالي. و`--port N` هو
الخيار الوحيد، والافتراضي 8080. ولا يوجد خيار `--help` بعد.

## ماذا يفعل

| الطلب | النتيجة |
|---|---|
| GET أو HEAD لملف | 200 مع `Content-Type` و`Content-Length` الصحيحين، وHEAD بلا جسم |
| مجلد | يخدم ملف `index.html` فيه، وإلا 404 |
| `../` أو رموز هروب مشفّرة | 403 إن كان الهدف موجودًا خارج المجلد، و404 إن لم يكن، ولا يُخدَّم أبدًا |
| `If-Modified-Since` مطابق لـ `Last-Modified` | 304 |
| طرق أخرى | 405 مع `Allow: GET, HEAD` |
| `Content-Length` خاطئ أو متعارض، أو أي `Transfer-Encoding` | 400 |
| جسم معلن أكبر من 64 كيبيبايت | 413 |
| ترويسة أكبر من 16 كيبيبايت | 431 |

ويُقطع العميل الذي لا يرسل شيئًا لمدة 10 ثوانٍ، فلا يحتجز خيطًا إلى ما لا نهاية.

```console
$ curl -si localhost:8899/nope.txt | head -1
HTTP/1.1 404 Not Found
$ curl -si --path-as-is localhost:8899/../etc/passwd | head -1
HTTP/1.1 404 Not Found
$ curl -si -H 'Content-Length: 999999' localhost:8899/ | head -1
HTTP/1.1 413 Payload Too Large
$ curl -si -X POST -H 'Transfer-Encoding: chunked' localhost:8899/ | head -1
HTTP/1.1 400 Bad Request
```

## الحدود

- استجابة واحدة لكل اتصال. لا اتصالات دائمة ولا pipelining ولا HTTP/2 ولا TLS.
- لا تُقرأ أجسام الطلبات أبدًا، ويُتحقق من تأطيرها المعلن فقط. لا رفع ملفات ولا
  نطاقات بايت ولا ضغط ولا تحكم بالوصول.
- خيط واحد لكل اتصال بلا مجمّع خيوط، فيكلّف سيل العملاء البطيئين خيطًا لكل منهم
  حتى 10 ثوانٍ.
- يجب أن يطابق `If-Modified-Since` قيمة `Last-Modified` المرسلة حرفيًا، وليس
  مقارنة كاملة لتواريخ HTTP.
- لا يوجد عرض لمحتويات المجلد.
- تُتبَع الروابط الرمزية إن كانت تشير إلى داخل المجلد.
- يُقرأ كل ملف كاملًا في الذاكرة قبل إرساله.

## ما لا يفعله

- لا اتصالات دائمة ولا pipelining ولا نطاقات بايت.
- لا مجمّع خيوط ولا حلقة أحداث.
- لا عرض للمجلدات ولا صفحات أخطاء مخصصة.
- لا إنهاء TLS.
- لا خيار `--help` ولا `--version`.

## الأداء

نحو 13,000 طلب في الثانية لملف حجمه 12 بايت مع عميل محلي واحد (الوسيط 0.074
مللي ثانية). هذا عميل واحد بلا pipelining، ولم أقِس الحمل المتزامن. الجهاز
والطريقة في [docs/benchmarks.md](docs/benchmarks.md).

## الاختبار

```sh
cargo build --locked
cargo test --locked
cargo test --release --locked
```

```console
$ cargo test --locked
running 37 tests
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

37 اختبارًا، منها تبادلات حقيقية عبر loopback على منافذ عشوائية للتأطير
والترويسات المفتّتة والمسارات والطلبات الشرطية. التشغيلات المسجّلة وجدول الحالات
في [docs/verification.md](docs/verification.md)، وكل الشيفرة في `src/main.rs` مع
خريطة الدوال في [docs/architecture.md](docs/architecture.md).

## الترخيص

MIT، انظر [LICENSE](LICENSE).

---

<p align="center">
  <img src="assets/negative-mark.svg" alt="علامة Negative" width="40" height="40"><br>
  <a href="README.md">English</a>
</p>

</div>
