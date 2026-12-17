<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <b>العربية</b>
</p>

<img alt="rustyfiles: مدير ملفات لنظامي Windows و macOS لا يتجمد أبداً. مكتوب بلغة Rust. مرسوم كنافذة rustyfiles على مجلد يحوي 100,000 ملف، فُتح في 105 مللي ثانية" src="docs/readme/cover.png" width="100%">

<p align="center">
  <b>مدير ملفات لا ينتظر القرص أبداً.</b><br>
  علامات تبويب (Tabs)، لوحتان جانبيتان، أرشيفات تُفتح كالمجلدات، ومعاينة بزر <kbd>Space</kbd>.<br>
  مكتوب من الصفر بلغة Rust، لنظام Windows والآن macOS أيضاً.
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0.1 ثانية</h3>لفتح مجلد يحوي 100,000 ملف<br><sub>مستكشف الملفات (File Explorer): 1.15 ثانية</sub></td>
    <td align="center" width="25%"><h3>أسرع 17× مرة</h3>في نسخ 10,000 ملف صغير<br><sub>1.0 ثانية، مستكشف الملفات: 17 ثانية</sub></td>
    <td align="center" width="25%"><h3>0.02 ثانية</h3>لإرسال 20,000 ملف إلى سلة المحذوفات<br><sub>محرك Windows نفسه: 2.3 ثانية</sub></td>
    <td align="center" width="25%"><h3>أسرع 10× مرات</h3>في قراءة RAR مقارنة بـ UnRAR الرسمي<br><sub>محركنا الخاص، rarchive</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/gelenmedya/rustyfiles/releases/latest"><img alt="أحدث إصدار" src="https://img.shields.io/github/v/release/gelenmedya/rustyfiles?label=download&labelColor=232326&color=ff6a1a"></a>
  <a href="https://github.com/gelenmedya/rustyfiles/releases"><img alt="التنزيلات" src="https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fgelenmedya%2Frustyfiles%2Fbadges%2Fdownloads.json"></a>
  <img alt="Windows 11، x64 و ARM64" src="https://img.shields.io/badge/Windows_11-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="macOS 26 على Apple silicon و Intel، نسخة تجريبية" src="https://img.shields.io/badge/macOS_26-Apple_silicon_and_Intel_(beta)-3d3d44?labelColor=232326">
  <a href="https://github.com/gelenmedya/rustyfiles/releases/latest"><img alt="كل إصدار يُفحص على VirusTotal: التقارير مرتبطة في نهاية ملاحظاته" src="https://img.shields.io/badge/VirusTotal-every_release_scanned-3d3d44?labelColor=232326"></a>
  <a href="LICENSE"><img alt="رخصة MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/gelenmedya/rustyfiles/releases/latest/download/rustyfiles-win-Setup.exe"><img alt="تنزيل لنظام Windows" src="https://img.shields.io/badge/Download_for_Windows-FF6A1A?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/gelenmedya/rustyfiles/releases/latest/download/rustyfiles-mac.dmg"><img alt="تنزيل لنظام macOS (تجريبي)" src="https://img.shields.io/badge/Download_for_macOS_(beta)-232326?style=for-the-badge&logo=apple&logoColor=white"></a>
  <a href="https://sourceforge.net/projects/rustyfiles/"><img alt="تنزيل من SourceForge" src="https://img.shields.io/badge/SourceForge-232326?style=for-the-badge&logo=sourceforge&logoColor=white"></a>
  <br>
  <a href="https://rustyfiles.com"><img alt="الموقع الإلكتروني" src="https://img.shields.io/badge/rustyfiles.com-232326?style=flat-square&logo=googlechrome&logoColor=white"></a>
  <a href="https://discord.gg/rustyfiles"><img alt="انضم إلى Discord" src="https://img.shields.io/badge/Discord-5865F2?style=flat-square&logo=discord&logoColor=white"></a>
  <a href="https://github.com/sponsors/gelenmedya"><img alt="ادعم على GitHub" src="https://img.shields.io/badge/Sponsor-EA4AAA?style=flat-square&logo=githubsponsors&logoColor=white"></a>
  <a href="https://www.buymeacoffee.com/ozerguzel"><img alt="اشترِ لي قهوة" src="https://img.shields.io/badge/Buy_me_a_coffee-FFDD00?style=flat-square&logo=buymeacoffee&logoColor=black"></a>
  <br>
  <sub>صنعه شخص واحد. إذا أصبح rustyfiles مدير ملفاتك اليومي، فكر في دعمه من فضلك.</sub>
</p>

> [!WARNING]
> **قد يصنّف Microsoft Defender وبعض برامج مكافحة الفيروسات الأخرى التنزيل على أنه حصان طروادة (مثل "Trojan:Win32/Wacatac.B!ml").
> هذا إنذار كاذب.** وهو تخمين من التعلم الآلي حول المُشغّل الصغير الذي يضعه المثبّت (Velopack) بجانب
> التطبيق. منذ الإصدار 1.1.6 أصبح ذلك المُشغّل من صنعنا، مبنياً من هذا المستودع (`crates/rf-launcher`)، في المثبّت والنسخة المحمولة (zip)
> وكل نسخة محدّثة. ما زلنا ننتظر شهادة توقيع الشيفرة (Code-Signing) من مؤسسة SignPath لتوقيع كل إصدار. تم
> الإبلاغ عن الملفات إلى Microsoft. التفاصيل والمستجدات في [#1200](https://github.com/gelenmedya/rustyfiles/issues/1200).

> [!IMPORTANT]
> **احصل على rustyfiles فقط من صفحة [الإصدارات (Releases)](https://github.com/gelenmedya/rustyfiles/releases) في هذا المستودع، أو من
> [rustyfiles.com](https://rustyfiles.com) (الذي يحيل إلى هنا)، أو من حزمة [Scoop](https://github.com/gelenmedya/scoop-rustyfiles) الخاصة به أو من [مرآة SourceForge](https://sourceforge.net/projects/rustyfiles/).**
> النسخ المثبتة تحدّث نفسها من الإصدارات. مواقع مثل rustyfiles.org ونسخ هذا المستودع تحت حسابات أخرى
> ليست ملكي، وملف التنزيل الذي عرضه rustyfiles.org لم يكن ملفنا. لن يطلب منك أحد من rustyfiles لصق أمر في
> PowerShell أو مربع التشغيل (Run) لتثبيته أو إصلاحه: أي تعليق أو رسالة تفعل ذلك هي برمجية خبيثة. يعرض GitHub بصمة SHA-256
> لكل ملف إصدار بجانبه، وتنتهي ملاحظات كل إصدار بنتائج فحصه على VirusTotal.

<p align="center">
  <a href="https://trendshift.io/repositories/346358?utm_source=trendshift-badge&amp;utm_medium=badge&amp;utm_campaign=badge-trendshift-346358"><img alt="rustyfiles على Trendshift: مستودع اليوم" src="https://trendshift.io/api/badge/trendshift/repositories/346358/daily" width="250" height="55"></a>
  <a href="https://trendshift.io/repositories/346358?utm_source=trendshift-badge&amp;utm_medium=badge&amp;utm_campaign=badge-trendshift-346358"><img alt="rustyfiles على Trendshift: مستودع Rust لليوم" src="https://trendshift.io/api/badge/trendshift/repositories/346358/daily?language=Rust" width="250" height="55"></a>
</p>

<table>
  <tr>
    <td width="33%" valign="top">
      <b>لا ينتظر القرص أبداً</b><br>
      عرض المجلدات والأيقونات والصور المصغرة وقائمة السياق وكل عملية نسخ تعمل خارج خيط النافذة (UI Thread).
      مشاركة شبكة بطيئة أو مجلد يحوي 100,000 ملف لا يمكن أن يجمّده.
    </td>
    <td width="33%" valign="top">
      <b>عمل المستكشف، بسرعة أكبر</b><br>
      علامات تبويب، لوحتان جانبيتان، أرشيفات كمجلدات، فهرس أسماء للبحث الفوري، إعادة تسمية جماعية، تراجع،
      ومحرك نسخ خاص: أسرع 17 مرة من مستكشف الملفات في الملفات الصغيرة.
    </td>
    <td width="33%" valign="top">
      <b>مجاني وملك لك</b><br>
      لا حساب، لا إعلانات، لا شيء يُرسل إلى أي مكان. برخصة MIT، وكل سطر متاح هنا للقراءة.
      التحديثات تُثبّت بهدوء في الخلفية.
    </td>
  </tr>
</table>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/readme/projects-dark.png">
  <img alt="rustyfiles يعرض مجلد Projects في عرض التفاصيل، مع علامات تبويب وشريط مسار ومجلدات مثبتة في الشريط الجانبي؛ النافذة زجاجية فوق خلفية سطح المكتب" src="docs/readme/projects-light.png" width="100%">
</picture>

<sub>Windows، مع خلفية HyperGlass التجريبية (الإعدادات › المظهر). الافتراضية هي Mica كما في المستكشف.</sub>

## ما مدى سرعته

<img alt="فتح المجلدات: rustyfiles مقابل File Explorer و Files و Arke و Sigma" src="docs/readme/compare-speed.png" width="100%">

مجلد يحوي 100,000 ملف يُفتح في 101 مللي ثانية بينما يعمل rustyfiles في الخلفية (الإعدادات › متقدم)، وفي 237 مللي ثانية من
تشغيل بارد للتطبيق؛ بينما يستغرق مستكشف الملفات 1.15 ثانية. كان rustyfiles الأسرع بين كل مديري الملفات الذين قسناهم، بما فيهم Arke،
في كل مجلد، سواء من تشغيل بارد أو أثناء العمل في الخلفية. الأرقام تأتي من اختبار السرعة المدمج في
التطبيق، الإعدادات › اختبار السرعة، لتتمكن من التحقق منها على جهازك بنفسك.

<details>
<summary><b>كل القياسات، وكيف أُخذت</b></summary>

#### فتح مجلد

الوقت من تشغيل التطبيق حتى استقرار قائمة المجلد، في نافذة جديدة. وسيط ثلاث محاولات بعد إحماء؛ المجلد
والبرامج موجودة مسبقاً في ذاكرة التخزين المؤقت للملفات في Windows لكل تطبيق. "في الخلفية": كانت عملية التطبيق تعمل مسبقاً، كما
يُبقيها rustyfiles و Arke و Files افتراضياً (rustyfiles: الإعدادات › متقدم › الاستمرار في العمل بالخلفية عند إغلاق النافذة). "من الصفر":
لم تكن أي عملية للتطبيق تعمل.

| المجلد | rustyfiles، في الخلفية | rustyfiles، من الصفر | File Explorer | [Files](https://files.community) (في الخلفية) | [Arke](https://github.com/Koimsurai/Arke)، في الخلفية | Arke، من الصفر | [Explorer++](https://explorerplusplus.com) | [Double Commander](https://doublecmd.sourceforge.io) |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| مجلد فارغ | **52 م.ث** | 180 م.ث | 972 م.ث | 700 م.ث | 74 م.ث | 291 م.ث | 494 م.ث | 544 م.ث |
| 1,000 ملف | **52 م.ث** | 195 م.ث | 1,147 م.ث | 1,489 م.ث | 78 م.ث | 300 م.ث | 824 م.ث | 590 م.ث |
| 10,000 ملف | **55 م.ث** | 216 م.ث | 1,088 م.ث | 1,707 م.ث | 84 م.ث | 313 م.ث | 1,986 م.ث | 589 م.ث |
| 100,000 ملف | **101 م.ث** | 237 م.ث | 1,148 م.ث | 3,962 م.ث | 111 م.ث | 362 م.ث | 14,913 م.ث | 1,395 م.ث |
| 2,000 صورة | **49 م.ث** | 191 م.ث | 1,152 م.ث | 1,401 م.ث | 51 م.ث | 302 م.ث | 839 م.ث | 548 م.ث |
| الذاكرة مع 100,000 ملف معروضة | 52 م.ب | 63 م.ب | 87 م.ب | 278 م.ب | 73 م.ب | 66 م.ب | 226 م.ب | 140 م.ب |

(م.ث = مللي ثانية، م.ب = ميغابايت)

[Sigma File Manager](https://github.com/aleksey-hoffman/sigma-file-manager) يبدأ في 346 مللي ثانية؛ لا يمكن إخباره أي مجلد يفتح،
لذلك ليس له صف خاص به. قِيس على جهاز واحد (Ryzen 7 9800X3D، 32 غيغابايت، NVMe SSD، Windows 11): rustyfiles 1.1.5 و Files 4.3 و
Arke 0.12 بتاريخ 2026-12-08؛ ومستكشف الملفات (عدا المجلد الفارغ) و Explorer++ و Double Commander بتاريخ 2026-12-02. الذاكرة هي مجموعة العمل الخاصة
لعملية النافذة نفسها (رقم مدير المهام)؛ وللتطبيقات ذات العمليات المتعددة تُحسب تلك العملية فقط.

#### مجلد من 100,000 ملف يتغير باستمرار

المجلد مفتوح، ملف واحد محدد، ثم يُعاد تسمية نحو 1,000 ملف في الثانية في الخلفية
لمدة 5 ثوانٍ:

| | |
|---|--:|
| من التشغيل إلى مجلد معروض (100,001 ملف) | 315 م.ث |
| القائمة تتبع التغييرات | كل ~750 م.ث |
| إعادة قراءة المجلد (خيط خلفية) | ~70 م.ث |
| العمل على خيط الواجهة لكل تحديث | 7–8 م.ث |
| التحديد والمؤشر | يبقيان على الملف المحدد |

أزمنة الإطارات أثناء تمرير المجلد نفسه نزولاً وصعوداً لمدة 7.7 ثانية، والتحديد (وبالتالي لوحة
المعاينة) يتحرك كل نصف ثانية، مع إعادة تسمية نحو 680 ملفاً في الثانية في الخلفية، على
شاشة 200 هرتز:

| | الوسيط | p95 | p99 | الأسوأ |
|---|--:|--:|--:|--:|
| كلفة الإطار على خيط الواجهة | 2.1 م.ث | 4.6 م.ث | 7.9 م.ث | 16.8 م.ث |
| الوقت بين الإطارات | 3.3 م.ث | 5.3 م.ث | 9.9 م.ث | 17.3 م.ث |

2,182 إطاراً في 7.7 ثانية؛ فجوة واحدة أطول من إطار 60 هرتز. قِسها بنفسك مع
`RUSTYFILES_TRACE_LIVE=1` و `RUST_LOG=warn,rf_app=info`، وسجّل الإطارات مع
`GPUI_FRAME_LOG=frames.tsv`.

#### علامة تبويب جديدة في نافذة مفتوحة

| المجلد | الوقت حتى استقرار القائمة |
|---|--:|
| 1,000 ملف | ~48 م.ث |
| 10,000 ملف | ~46 م.ث |
| 100,000 ملف | ~129 م.ث |

كل علامة تبويب إضافية تكلف نحو 3 ميغابايت من الذاكرة (علامة واحدة: ~32 م.ب، 25 علامة: ~103 م.ب).

#### البحث باسم الملف

يحتفظ rustyfiles بفهرس أسماء للأقراص المحلية ويجيب على عمليات البحث منه. البحث في كل
المجلدات الفرعية لمجلد مستخدم يحوي 3.6 مليون ملف ومجلد عن "rapor"، مع قياس الوقت حتى توقفت النتائج
على الشاشة عن التغير:

| | الوقت |
|---|--:|
| rustyfiles 0.4 | **0.38 ثانية** |
| File Explorer | 1.8 ثانية (أسرع محاولة من 4؛ الأخريات استغرقت 11–32 ثانية) |

الفهرس يخزن كل اسم مختلف مرة واحدة: قرص يحوي 4.8 مليون إدخال لكن 490 ألف
اسم مختلف يأخذ 61 ميغابايت. مراقب مجلدات يُبقيه محدثاً أثناء عمل rustyfiles؛ وبين الجلسات،
يقول سجل تغييرات NTFS (يُقرأ دون صلاحيات المدير) أي المجلدات تغيرت، فلا يُعاد عند البدء
إلا سرد تلك فقط: 0.2 ثانية للقرص C: هنا، بينما يستغرق الاستعراض الكامل 30 ثانية. بيانات التطبيقات وذاكرات التخزين المؤقت و
`node_modules` و `.git` مستثناة؛ والبحث الذي يبدأ داخل أحدها يستعرض القرص:

| `*.dll` تحت `C:\Windows` (342,492 عنصراً، 116,851 مجلداً، ذاكرة التخزين دافئة) | الوقت |
|---|--:|
| rustyfiles | **7.8 ثانية** |
| `dir /s /b` | 53 ثانية |
| PowerShell `Get-ChildItem -Recurse` | 105 ثوانٍ |

يبحث على ستة خيوط ذات أولوية خلفية، فتبقى بقية الجهاز مستجيبة،
ولا يتبع نقاط الوصل (Junctions)، ولهذا يجد 454 تكراراً أقل.

#### المعاينة بزر Space (DirectLook)

| الملف | المحتوى جاهز، من لحظة ضغط الزر |
|---|--:|
| JPEG، 3840 × 2160 | 24–86 م.ث |
| شيفرة مصدرية، مع تلوين الصياغة | 23–44 م.ث |
| أرشيف 7z (مع عرض المحتويات) | 19–31 م.ث |
| MP3 (الوسوم، كلمات الأغنية) | 27–32 م.ث |
| فيديو H.264، 1080p | أول إطار في 146–185 م.ث |

#### الأرشيفات

قراءة RAR بمحرك [rarchive](https://github.com/gelenmedya/rarchive) الخاص بنا، مقابل
UnRAR الرسمي (فك الترميز والتحقق من كل CRC، والأرشيفات في ذاكرة التخزين المؤقت للملفات):

| الأرشيف | UnRAR | rarchive |
|---|--:|--:|
| 1.3 غيغابايت، قاموس 32 ميغابايت، 195 ملفاً | 2.79 ثانية | **0.28 ثانية** (10×) |
| 400 ميغابايت صلب (Solid) | 0.95 ثانية | **0.21 ثانية** (4.5×) |
| 400 ميغابايت، 520 ملفاً | 1.03 ثانية | **0.063 ثانية** (16×) |

#### النسخ

<img alt="النسخ: rustyfiles مقابل File Explorer و robocopy و FastCopy و TeraCopy" src="docs/readme/copy-speed.png" width="100%">

من قرص NVMe SSD إلى آخر (من C: إلى E:)، كل أداة حتى تقول إنها انتهت، وسيط ثلاث محاولات:

| | rustyfiles | File Explorer / Files (محرك Windows) | robocopy /MT:16 | FastCopy 5.12 | TeraCopy |
|---|--:|--:|--:|--:|--:|
| 10,000 ملف صغير (40 ميغابايت) | **1.0 ثانية** | 17.0 ثانية | **1.0 ثانية** | 5.1 ثانية | 5.3 ثانية |
| 150 صورة ومقطعاً (3.3 غيغابايت) | **0.70 ثانية** | 1.32 ثانية | 0.82 ثانية | 0.98 ثانية | 3.02 ثانية |
| ملف واحد 4.3 غيغابايت | 1.53 ثانية | 1.92 ثانية | 1.66 ثانية | **1.35 ثانية** | 3.41 ثانية |
| 10,000 ملف صغير إلى SSD بلا DRAM (exFAT) | 3.9 ثانية | 44.9 ثانية | **2.0 ثانية** | 32.5 ثانية | 17.4 ثانية |

على قرص دوّار (وكذلك في علبة USB) ينسخ rustyfiles ملفاً واحداً في كل مرة، كما يفعل مستكشف الملفات.

#### الحذف والاستخراج

| | rustyfiles | محرك Windows (مستكشف الملفات) |
|---|--:|--:|
| 20,000 ملف (2.48 غيغابايت) إلى سلة المحذوفات | **0.02 ثانية** | 2.3 ثانية |
| استخراج ZIP يحوي 10,000 ملف | **3.2 ثانية** | 26.2 ثانية |

سباق سلة المحذوفات هو [اختبار Arke نفسه](https://github.com/Koimsurai/Arke/blob/main/docs/benchmarks.md): 20 مجلداً من 1,000 ملف،
مقياساً من زر الحذف (Delete) حتى يختفي المجلد. استغرق Arke 0.12 نحو 22 مللي ثانية على الملفات نفسها (وسيط ثلاث محاولات؛ rustyfiles نحو 19 مللي ثانية).

محرك النسخ يعالج تعارض الأسماء بنفسه
(الاستبدال أو التخطي أو الاحتفاظ بالاثنين)، ويتوقف مؤقتاً ويستأنف، ويمكنه التحقق من كل نسخة بايتاً بايت ويمكنه تحديد
سرعته القصوى. سكربت اختبار النسخ هو `crates/rf-win/examples/copybench.rs`.

كل الأرقام: جهاز واحد (Ryzen 7 9800X3D، 32 غيغابايت، NVMe SSD، Windows 11)، نوفمبر وديسمبر 2026.

</details>

## ماذا يفعل

- **التصفح.** علامات تبويب يمكن سحبها لتصبح نافذة مستقلة، جلسات محفوظة، لوحة مزدوجة، عروض التفاصيل والشبكة والقائمة
  والأعمدة والصور، التجميع، لوحة معاينة، وسوم ملونة، الرف (Shelf)، مشاركات الشبكة، FTP و SFTP.
- **الملفات.** تراجع وإعادة، إعادة تسمية جماعية، أحجام المجلدات عند الطلب، استخدام القرص بخريطة شجرية (Treemap)، قائمة
  السياق الكاملة للمستكشف، والسحب والإفلات مع كل التطبيقات الأخرى.
- **الأرشيفات.** ZIP و 7z و RAR و tar و ISO تُفتح كالمجلدات؛ ويمكن تعديل ZIP و 7z و tar من الداخل.
- **التحويل.** زر الفأرة الأيمن › تحويل (Convert) يحوّل الصور والصوت والفيديو والمستندات والجداول والأرشيفات إلى
  صيغ أخرى.
- **البحث.** فهرس أسماء لأقراصك، وبحث سريع (<kbd>Alt</kbd>+<kbd>Space</kbd>) يشمل
  التطبيقات والملفات والإشارات المرجعية للمتصفح وإعدادات Windows.
- **Windows.** اختيارياً مدير الملفات الافتراضي، بما في ذلك <kbd>Win</kbd>+<kbd>E</kbd> وحوارات
  الفتح والحفظ في التطبيقات الأخرى. تجريبي: شريط Dock وقائمة ابدأ وسطح المكتب، حتى مكان Explorer.
- **49 لغة**، تتبع لغة النظام.

<details>
<summary><b>كل ميزة بالتفصيل</b></summary>

**التصفح.** علامات تبويب يمكن سحبها لإعادة الترتيب أو إخراجها إلى نافذة جديدة؛ ويمكن تثبيت العلامة
وإعطاؤها اسماً. احفظ علامات تبويب نافذة،
بما فيها اللوحات المقسّمة، كجلسة مسماة وافتحها لاحقاً. علامة التبويب الجديدة تفتح الصفحة الرئيسية أو المجلد
الذي أنت فيه (الإعدادات › عام). لوحة مزدوجة. عروض التفاصيل والشبكة والقائمة والأعمدة (القائمة يمكن أن تمتلئ
عموداً عموداً كما في المستكشف)، وعرض صور يرتب الصور بأشكالها الخاصة
(<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>6</kbd>)، عناصر مدمجة كالعرض المدمج في المستكشف، تجميع،
لوحة معاينة، بحث، وسوم ملونة، الرف (Shelf)، المكتبات، مشاركات الشبكة، FTP و SFTP (تُفتح
مجلدات الخادم في علامة تبويب). يمكن فرز التفاصيل بعدة أعمدة: <kbd>Shift</kbd>+نقر على
عنوان ثانٍ. الصور المصغرة تُحفظ على القرص، فيُفتح المجلد أسرع في المرة الثانية (الإعدادات › الملفات).
عمود حالة Git. أحجام المجلدات عند الطلب: انقر "احسب الحجم"؛ وتُتذكر عبر إعادات التشغيل ويمكنها
إظهار الحجم على القرص. "إظهار استخدام القرص" على مجلد أو قرص يسرد ما يشغل المساحة، الأكبر أولاً،
بجانب خريطة شجرية يمكن النقر خلالها، ويجد الملفات ذات المحتوى نفسه كي تذهب النسخ الزائدة
إلى سلة المحذوفات مع الاحتفاظ بواحدة من كل ملف. المجلدات الافتراضية مثل المكتبات والمعرض تُفتح في
rustyfiles، والأجهزة التي يسردها Windows تحت "هذا الكمبيوتر" (الهواتف عبر USB أو Phone Link) تظهر تحت
الأجهزة في الصفحة الرئيسية. مجلدات السحابة التي يعرفها Windows (OneDrive و Proton Drive و Dropbox و MEGA و
غيرها) موجودة في الشريط الجانبي.

**الملفات.** تراجع وإعادة لعمليات إعادة التسمية والنسخ والنقل والحذف إلى سلة المحذوفات و
تسطيح المجلدات. إعادة تسمية جماعية. استنساخ أو نسخ أو نقل إلى اللوحة الأخرى، ولصق نص منسوخ أو
صورة كملف جديد. قارن مجلدي اللوحتين (<kbd>Shift</kbd>+<kbd>F2</kbd>): ما ينقصه المجلد
الآخر أو ما لديه أحدث أو أقدم أو بحجم آخر يُعلَّم، و"حدّد ما يختلف" يختار ما يجب
نسخه، و"قارن محتويات اللوحتين أيضاً" يقرأ الملفات التي ما زالت تبدو متشابهة. الأوقات التي تفصلها ثوانٍ
تحسب متساوية (FAT يحفظها بدقة ثانيتين)، لكن قرص FAT أو exFAT قد يخزن التوقيت المحلي:
الملفات المنسوخة إليه قبل تغيير التوقيت الصيفي قد تظهر بعدها أحدث أو أقدم بساعة. قائمة سياق المستكشف الكاملة مع "إرسال إلى"، والسحب والإفلات مع المستكشف
وسطح المكتب والمتصفحات و Outlook، وأهداف إفلات على علامات التبويب والمجلدات المثبتة والمجلدات والبرامج. أرسل
الملفات إلى أجهزتك الأخرى مع [Ferry](#ferry)، ونزّل مع [HyperDownload](#hyperdownload).

**الأرشيفات.** ZIP و 7z و RAR وعائلة tar و ISO تُفتح كالمجلدات، بما فيها ZIP و 7z
و RAR المحمية بكلمة مرور. أضف واحذف وأعد التسمية داخل ZIP و 7z و tar. أنشئ ZIP و 7z و tar.zst على كل
الأنوية. القراءة تتم بمحرك [rarchive](https://github.com/gelenmedya/rarchive)، محركنا الخاص النقي بلغة Rust
(ومتاح أيضاً [على crates.io](https://crates.io/crates/rarchive)): يفك ترميز أرشيف WinRAR بحجم 1.3 غيغابايت
أسرع عشر مرات من UnRAR.

**التحويل.** زر الفأرة الأيمن › تحويل (Convert) يكتب الصور (يدخل JPEG و PNG و WebP و AVIF و GIF و ICO و JPEG XL و SVG
و RAW الكاميرات)، والصوت (يدخل MP3 و AAC و FLAC و WAV و AIFF و OGG و Opus)، والفيديو (MP4 أو صوت فقط أو
GIF متحرك أو إطار كصورة)، والمستندات (Markdown و HTML ونص إلى PDF و DOCX، وصور
في PDF واحد، وصفحات PDF إلى صور)، والجداول (CSV و TSV و XLSX و ODS و JSON و HTML و Markdown) والأرشيفات
(إلى ZIP أو 7z أو tar.zst) كصيغ أخرى، بجانب الملفات الأصلية. الشيفرة لنا؛ وفي AAC والفيديو
يستخدم مرمّزات Windows نفسها. النقر بالزر الأوسط على ملف يفتح حلقة من الصيغ التي يمكن أن يصبح إليها؛
<kbd>Shift</kbd>+نقر يسأل عن خيارات الصيغة (الجودة ومعدل البت وما إلى ذلك) ويمكنه الاحتفاظ بها
كافتراضيات. `rustyfiles convert <files> --to <format>` يفعل الشيء نفسه من الطرفية.

**Windows.** اختيارياً مدير الملفات الافتراضي: المجلدات و <kbd>Win</kbd>+<kbd>E</kbd> و "هذا الكمبيوتر"
وسلة المحذوفات تُفتح في rustyfiles. واختيارياً، حوارات الفتح والحفظ واختيار المجلد في التطبيقات الأخرى
تُفتح في rustyfiles أيضاً (الإعدادات › متقدم)، وزر التثبيت هناك يحفظ مجلد بداية لكل
تطبيق. الصور والفيديوهات المفتوحة في Photos أو تطبيق متجر آخر تأتي مع مجلدها، فيعمل
السابق والتالي فيها. مسارات `/select,` و `shell:` الخاصة بالمستكشف تعمل. Mica والوضع الداكن و
لون التمييز الخاص بالنظام. عندما تشبع لعبة أو عرض (Render) معالج الرسوميات، ينتقل الرسم إلى المعالج المركزي ويعود
دون أي وميض. الإعدادات فيها اثنتا عشرة فئة، و"الإعداد السريع" في الصفحة الرئيسية يسرد ما يستخرج
أقصى فائدة من rustyfiles، كل واحد على بعد نقرة. قارئات الشاشة تقرأ قائمة الملفات وعلامات التبويب والشريط الجانبي
وشريط الأدوات ونافذة الفتح والحفظ.

**الأوامر في شريط العنوان.** كما في المستكشف: اضغط <kbd>Ctrl</kbd>+<kbd>L</kbd>، اكتب `cmd` أو
`powershell` أو `wt` أو `code .` واضغط <kbd>Enter</kbd>. يُؤخذ النص أولاً كمكان (مسار أو قرص أو `%VAR%` أو `shell:`)؛ ومجلد أو ملف بذلك الاسم في المجلد المفتوح يتقدم دائماً.
فقط عندما لا يوجد مثل هذا المكان يُبحث عن الكلمة الأولى كبرنامج، بالطريقة التي يعمل بها مربع التشغيل (Run)،
ويُشغَّل في المجلد المفتوح. لا شيء يُشغَّل من اقتراح إكمال، ولا تُطلب صلاحيات
المدير. مفتاح تحت الإعدادات › الملفات والمجلدات › السلوكيات يوقفه.

**التنظيم.** قواعد لمجلد: شروط على الاسم والامتداد والنوع والحجم والعمر، وإجراء واحد
(نقل، أو نقل إلى مجلد مبني من قالب، أو إعادة تسمية، أو سلة المحذوفات). التشغيل اليدوي يعرض
كل خطوة في معاينة ولا ينقل شيئاً قبل "تطبيق"، ويمكن التراجع عن التشغيل. لا شيء يُحذف
نهائياً ولا شيء يُكتب فوقه. القواعد التي تعمل تلقائياً معطلة افتراضياً.

**البحث.** البحث السريع (<kbd>Alt</kbd>+<kbd>Space</kbd>) يجد التطبيقات والملفات والمجلدات،
وإشارات المتصفح المرجعية وصفحات إعدادات Windows. ما تفتحه كثيراً يأتي أولاً، وما اخترته لنفس
الأحرف سابقاً يكون الصف الأول.

**اللغات.** 49 لغة، تتبع لغة عرض النظام (أو اختر واحدة في الإعدادات ›
عام). الواجهة مكتوبة بالتركية والإنجليزية؛ واللغات الأخرى بدأت من صياغة مجتمع Files
وتُرجمت آلياً من هناك. الأسماء والنصوص من اليمين إلى اليسار تُقرأ من اليمين
إلى اليسار (بفضل @ialhabbal)؛ لكن الواجهة نفسها ليست معكوسة الاتجاه بعد. التصحيحات مرحب بها:
كل لغة ملف JSON واحد في `crates/rf-app/locales/`.

</details>

<img alt="rustyfiles يعرض مجلداً من خلفيات Windows في عرض الشبكة، واحدة محددة وتظهر في لوحة المعاينة على اليمين، على خلفية HyperGlass" src="docs/readme/grid.png" width="100%">

## DirectLook

حدد ملفاً واضغط <kbd>Space</kbd>: فيديو وصوت بمشغلهما الخاص، صور، نصوص
وشيفرة، محتويات الأرشيفات، وبطاقة تفاصيل لكل ما عداها. مفاتيح الأسهم تتنقل عبر
المجلد بينما تبقى مفتوحة؛ حدد ملفين واضغط <kbd>Space</kbd> لمقارنتهما. يمكن
تحديد النص ونسخه. يعمل كبرنامج مستقل، فلا يثقل فيديو ثقيل مدير الملفات
أبداً، وإذا فعّلته فإنه يعمل في المستكشف وعلى سطح المكتب أيضاً (الإعدادات › DirectLook).

## Ferry

أرسل الملفات والمجلدات إلى rustyfiles على أجهزتك الأخرى في الشبكة نفسها، بالطريقة التي يعمل بها AirDrop:
زر الفأرة الأيمن › **أرسل مع Ferry**. معطل حتى تفعّله في الإعدادات › Ferry.

<img alt="الإعدادات › Ferry مع جهازين قريبين، كمبيوتر Windows مقترن بسرعته المقاسة و MacBook بسرعة مقدرة؛ إشعار Windows يسأل عما إذا كان سيقبل ملفات من MacBook، وشريط الحالة يعرض نقلًا عند 61 بالمئة" src="docs/readme/ferry.png" width="100%">

<sub>رسم للإعدادات › Ferry بأجهزة وهمية، بأسلوب التطبيق وكلماته الخاصة.</sub>

<details>
<summary><b>كيف يعمل Ferry</b></summary>

- مشفر من الطرف إلى الطرف (QUIC مع TLS 1.3)، مباشرة من جهاز إلى جهاز: لا خادم، لا حساب،
  لا شيء يغادر شبكتك.
- اقترن أجهزتك كما تقترن Bluetooth: كلاهما يعرض الرمز نفسه المكون من ستة أرقام. ملفات الجهاز المقترن
  يمكن أن تصل دون سؤال؛ وكل ما عداه يُسأل عنه أولاً في إشعار.
- أنت تختار من يمكنه رؤية جهازك: لا أحد، أو أجهزتك المقترنة (الافتراضي)، أو الجميع لمدة
  عشر دقائق. أثناء فتح الإعدادات › Ferry يمكن للجميع رؤيته، ليتمكن جهاز جديد من العثور عليه.
- النقل الذي ينقطع يكمل من حيث توقف، ويُفحص كل ملف قبل أن يأخذ
  اسمه. الملفات المستلمة تُعلَّم كمنزَّلة، فيسأل SmartScreen قبل تشغيل أي برنامج بينها.
- كل جهاز يعرض سرعة مقدرة، و**اختبار السرعة** يقيسها في الاتجاهين في ثوانٍ قليلة.
- تطبيق macOS يتحدث البروتوكول نفسه، الموثق في [docs/nearby-protocol.md](docs/nearby-protocol.md).
  قد يسأل جدار حماية Windows عن Ferry: اسمح له في الشبكات الخاصة.

</details>

## HyperDownload

مدير التنزيلات الخاص بـ rustyfiles، إضافة: الإعدادات › الإضافات › HyperDownload › **تثبيت**. ملف
واحد عبر اتصالات متعددة في آن واحد، يتوقف ويستأنف من حيث توقف، تورنت وروابط magnet،
صفحة تنزيلات، وفيديوهات تُشغَّل في DirectLook قبل اكتمالها. هو برنامج
منفصل ([المصدر](https://github.com/gelenmedya/hyperdownload)، MIT)، يُنزَّل فقط عندما تنقر
تثبيت، ويُتحقق منه مقابل بصمة SHA-256 أولاً، ويمكن إزالته في أي وقت.

## الإضافات

الإعدادات › الإضافات فيها إضافتان أخريان، تُثبَّتان بالطريقة نفسها ومن صنعنا (MIT): **HyperTask**، مدير
مهام لا تتعلق نافذته أبداً ([المصدر](https://github.com/gelenmedya/hypertask))، ويمكن لشريط Dock
فتحه بدلاً من مدير مهام Windows، و **inalterm**، طرفية GPU لنظام Windows (تجريبية،
[المصدر](https://github.com/gelenmedya/inalterm)). حتى الآن على الفرع main فقط، في الإصدار القادم: الصفحة
متجر من البطاقات، كل واحدة موسومة rustyfiles أو المجتمع، مع قسم سمات (Themes) يثبت سمة
ألوان ويطبقها.

## تجريبي على Windows: HyperGlass وشريط Dock وسطح المكتب

معطل افتراضياً وفي مرحلة مبكرة: بُني وجرّب على جهاز واحد بشاشتين. توقع حواف خشنة، ونرجو
الإبلاغ عما تجده. في ثلاث من الطرق الأربع لتشغيل rustyfiles (الإعدادات › عام › كيف يعمل rustyfiles)
يبقى Explorer يعمل في الأسفل ولا شيء من Windows يُزال أو يُستبدل على القرص. أما
الرابعة، rustyfiles كصدفة (Shell) نظام Windows، فلا تبدأ Explorer عند تسجيل الدخول؛ حارس صغير يعيد Explorer
إذا حدث خطأ، وإلغاء التثبيت تعيد كل شيء كما كان.

<img alt="سطح مكتب مع شريط Dock الخاص بـ rustyfiles في الأسفل (ثلاث جزر: ابدأ والبحث، التطبيقات المثبتة والعاملة، صينية النظام والساعة)، لوحة ابدأ الخاصة بـ Dock مفتوحة على اليسار مع التطبيقات المثبتة والملفات الحديثة، HyperSearch في الوسط مع التطبيقات الموجودة لكلمة adobe، ومركز التحكم على اليمين مع Wi-Fi و Bluetooth و Ethernet والأغنية المشغلة ومستوى الصوت والسطوع" src="docs/readme/shell.png" width="100%">

<sub>ابدأ و HyperSearch ومركز التحكم، مجمعة من ثلاث لقطات لسطح المكتب نفسه (لا تُفتح جميعاً في آن واحد).</sub>

<details>
<summary><b>ماذا يفعل كل جزء</b></summary>

- **HyperGlass** (الإعدادات › المظهر) خلفية خامسة: خلفية النافذة زجاج
  يعطّم ويشوّش ما خلفه.
- **شريط Dock** (الإعدادات › Dock، مفتاح واحد) يضع ثلاث جزر زجاجية في أسفل كل شاشة
  مكان شريط مهام Windows: لوحة ابدأ وبحث خاص به، التطبيقات العاملة والمثبتة مع
  معاينات النوافذ، أيقونات الصينية، مركز تحكم ولوحة إشعارات. أثناء عمله، نقرة
  على مفتاح Windows تفتح ابدأ الخاص بـ Dock و <kbd>Alt</kbd>+<kbd>Tab</kbd> يفتح مبدّله.
  أطفئ Dock وتعود أدوات Windows نفسها.
- **سطح المكتب** الذي يرسمه rustyfiles يأتي مع Dock: خلفيتك وأيقوناتك، مع خيار
  للزوايا المستديرة.
- **نمط Dock** (الإعدادات › Dock): جزر منفصلة أو شريط واحد، ويمكن للتطبيقات أن تجلس
  بجانب ابدأ والبحث مباشرة.
- **HyperIsland** (الإعدادات › Dock › HyperIsland، معطل افتراضياً): الجزيرة الوسطى تنمو صعوداً
  لتعرض ما تغير للتو: مستوى الصوت، السطوع، الأغنية التي بدأت، سماعة رأس، الشاحن،
  لغة لوحة المفاتيح، قرص USB آمن الإزالة.
- **كصدفة نظام (Shell).** بدون Explorer، تعمل <kbd>Win</kbd>+<kbd>R</kbd> و <kbd>Win</kbd>+<kbd>I</kbd> و
  <kbd>Win</kbd>+<kbd>Space</kbd>، وتُفتح إعدادات Windows، ويُؤخذ قصاصة شاشة بـ
  <kbd>Win</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> أو زر مركز التحكم أو `rustyfiles --snip`؛ ويمكن
  لإشعارها نسخ نص الصورة، مقروءاً بخاصية OCR الخاصة بـ Windows.
- **HyperMouse** (على main حتى الآن، معطل افتراضياً): حركة المؤشر تُموَّه، والمؤشر يكبر
  عندما تهز الفأرة.
- **سطوع لكل شاشة.** Windows لديه منزلق فقط لشاشة الحاسوب المحمول نفسها؛ مركز تحكم
  Dock لديه واحد لكل شاشة. الشاشات الخارجية تُضبط عبر DDC/CI، الذي تتحدثه تقريباً كل
  شاشات سطح المكتب في السنوات الخمس عشرة الأخيرة عبر DisplayPort و HDMI و DVI. إذا لم يكن لشاشة
  منزلق، تحقق من أن DDC/CI مفعّل في قائمتها الخاصة؛ بعض أجهزة الدمج (Docks) ومفاتيح KVM والمحولات لا
  تمرّره.

</details>

## macOS (تجريبي)

مدير الملفات نفسه، مرسوماً محلياً بـ AppKit و Liquid Glass فوق نواة Rust نفسها: علامات
تبويب، لوحة مزدوجة، كل العروض، Quick Look على <kbd>Space</kbd>، أرشيفات كمجلدات، إعادة تسمية
جماعية، استخدام القرص، الرف، الوسوم الملونة، حالة Git، الاتصال بخادم، Ferry ونفس اللغات الـ 49. شريط Dock و
سطح المكتب و HyperSearch و DirectLook تبقى على Windows في الوقت الحالي، ونسخة Mac من HyperDownload تتبع في
إصدارها الخاص. أجهزة Mac بشرائح Apple silicon و Intel مع macOS 26 (Tahoe). يحدّث نفسه مثل تطبيق Windows.

## التثبيت

> **نزّل rustyfiles فقط من إصدارات هذا المستودع، أو [rustyfiles.com](https://rustyfiles.com) أو winget أو Scoop أو Homebrew أو [SourceForge](https://sourceforge.net/projects/rustyfiles/).** موقع rustyfiles.org والمواقع المشابهة الأخرى ليست لنا: rustyfiles.org يقدم نسخة فيها معدّن عملات رقمية خفي ([#1204](https://github.com/gelenmedya/rustyfiles/issues/1204)).

**Windows.** [نزّل rustyfiles-win-Setup.exe](https://github.com/gelenmedya/rustyfiles/releases/latest/download/rustyfiles-win-Setup.exe)
(نحو 50 ميغابايت) وافتحه. إذا قال Windows "Windows protected your PC"، انقر **مزيد من المعلومات** ثم
**التشغيل على أي حال**: المثبّت غير موقّع بشهادة بعد، وكل إصدار يُفحص على
[VirusTotal](https://www.virustotal.com) (التقارير مرتبطة في نهاية ملاحظات إصداره).
يفتح rustyfiles تلقائياً ويكون في قائمة ابدأ. لا حاجة لكلمة مرور المدير؛ التحديثات تُثبّت
بهدوء في الخلفية.

**macOS (تجريبي).** [نزّل rustyfiles-mac.dmg](https://github.com/gelenmedya/rustyfiles/releases/latest/download/rustyfiles-mac.dmg)،
افتحه واسحب rustyfiles إلى التطبيقات (Applications). هو موقّع ومصدق من Apple، فيُفتح مثل أي
تطبيق Mac آخر.
أو مع [Homebrew](https://brew.sh)، من مخزنه الخاص ([tap](https://github.com/gelenmedya/homebrew-rustyfiles)):

```
brew install --cask gelenmedya/rustyfiles/rustyfiles
```

<details>
<summary><b>Scoop، النسخة المحمولة، ARM64، مدير الملفات الافتراضي، إلغاء التثبيت</b></summary>

**مع [Scoop](https://scoop.sh):**

```powershell
scoop bucket add rustyfiles https://github.com/gelenmedya/scoop-rustyfiles
scoop install rustyfiles/rustyfiles
```

**المحمول أو ARM64:** نسخة محمولة (zip) ومثبّت ARM64 (`rustyfiles-win-arm64-Setup.exe`) متوفران
في صفحة [الإصدارات](https://github.com/gelenmedya/rustyfiles/releases). يتطلب Windows 11
(Windows 10 غير مختبر). نسخة Linux قيد التطوير على main؛ لا يوجد تنزيل لـ Linux بعد.

**المجلدات و <kbd>Win</kbd>+<kbd>E</kbd> في rustyfiles:** فعّل الإعدادات › متقدم › تعيين
كمدير الملفات الافتراضي. يمكنك إيقافه في أي وقت.

**إلغاء التثبيت** مثل أي تطبيق، من إعدادات Windows › التطبيقات. كل ما غيّره rustyfiles يعود
إلى مستكشف الملفات.

**حوارات الفتح/الحفظ في التطبيقات الأخرى تفشل أو تتعطل** بعد إزالة ملفات rustyfiles دون
إلغاء تثبيت (ماسح فيروسات، تحديث معطل)؟ تشغيل rustyfiles مجدداً يصلحها. إذا لم يعد
يبدأ، أمر PowerShell هذا يعيد لكل تطبيق حوار Windows الأصلي:

```powershell
Remove-Item -Recurse "HKCU:\Software\Classes\CLSID\{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}", "HKCU:\Software\Classes\CLSID\{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}"
```

</details>

<details>
<summary><b>البناء من المصدر</b></summary>

تحتاج [Rust](https://rustup.rs) 1.95 أو أحدث وأدوات Visual Studio Build Tools مع
حزمة عمل "Desktop development with C++" (اعتمادية واحدة، zstd، تترجم شيفرة C).

```powershell
git clone https://github.com/gelenmedya/rustyfiles
cd rustyfiles
.\scripts\install.ps1            # يبني، ثم يثبت لمستخدمك
.\scripts\install.ps1 -Default   # ويجعله أيضاً مدير الملفات الافتراضي
.\scripts\install.ps1 -Uninstall
```

`cargo run --release -p rf-app --bin rustyfiles` يشغّله دون تثبيت. تطبيق macOS يعيش في `macos/` و
`crates/rf-mac`، خارج مساحة عمل Windows.

</details>

**أسئلة أو أفكار؟** تعال وسلّم علينا في [Discord](https://discord.gg/rustyfiles)، أو زر
[rustyfiles.com](https://rustyfiles.com).

## تحت الغطاء

<details>
<summary><b>لوحة المفاتيح</b></summary>

| المفاتيح | الإجراء |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | علامة تبويب جديدة، إغلاق علامة، إعادة فتح علامة مغلقة |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> أو <kbd>Alt</kbd>+<kbd>D</kbd> | شريط العنوان |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> | البحث (<kbd>Enter</kbd> يبحث في المجلدات الفرعية أيضاً) |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> أو <kbd>F1</kbd> | لوحة الأوامر |
| <kbd>Ctrl</kbd>+<kbd>P</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>A</kbd> | ابحث عن مجلد زرته، ابحث عن علامة تبويب |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>1</kbd> … <kbd>6</kbd> | التفاصيل، الشبكة، الأعمدة، البطاقات، القائمة، الصور |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd>، <kbd>F6</kbd> | لوحة مزدوجة، التبديل بين اللوحتين |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | نسخ، نقل إلى اللوحة الأخرى |
| <kbd>Shift</kbd>+<kbd>F2</kbd> | مقارنة اللوحتين |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>D</kbd> | استنساخ |
| <kbd>Alt</kbd>+<kbd>P</kbd>، <kbd>Ctrl</kbd>+<kbd>B</kbd> | لوحة المعاينة، الشريط الجانبي |
| <kbd>Space</kbd> | DirectLook |
| <kbd>F2</kbd> | إعادة تسمية (إعادة تسمية جماعية مع عدة عناصر محددة) |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | تراجع، إعادة |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | إظهار العناصر المخفية |

كل اختصار يمكن تغييره في الإعدادات › الإجراءات: انقر أمراً، ثم اضغط المفاتيح الجديدة.

</details>

<details>
<summary><b>هيكل المشروع</b></summary>

| الحزمة (Crate) | ماذا تحوي |
|---|---|
| `crates/rf-app` | واجهة Windows، وبرنامجاها: `rustyfiles` و `directlook` (`src/look/`) |
| `crates/rf-win` | تكامل Windows والصدفة، ومحرك عمليات الملفات |
| `crates/rf-core` | النموذج المشترك بين المنصتين: المواقع، السجل، الإدخالات، الصيغ |
| `crates/rf-archive` | عمليات الأرشيف: تصفح، استخراج، إنشاء، تعديل |
| `crates/rf-nearby` | Ferry، مشترك مع تطبيق macOS |
| `crates/rf-convert` | نواة المحوّل: ما يتحول إلى ماذا، والكتابة |
| `crates/rf-launcher` | الملف الصغير `rustyfiles.exe` الذي يضعه المثبّت بجانب التطبيق |
| `crates/rf-linux` | نسخة Linux، عمل قيد التقدم |
| `crates/rf-player` | مشغل الفيديو والصوت في DirectLook |
| `crates/rustdecoder` | محرك الفيديو الخاص بنا، عمل قيد التقدم: MP4/MOV و MKV/WebM؛ H.264 و HEVC و VP9 و AV1 مفكوكة على بطاقة الرسوميات عبر D3D11 Video، مطابقة بتًا ببت لـ ffmpeg / dav1d في اختباراتها؛ ProRes و DNxHR على المعالج المركزي؛ الصوت ومزامنة الصوت/الصورة ([التصميم](docs/design/rustdecoder.md)) |
| `macos/`، `crates/rf-mac` | تطبيق macOS (AppKit) وجسره إلى نواة Rust |

واجهة Windows مبنية بـ [GPUI](https://gpui.rs)، الإطار الذي يقف خلف محرر Zed.
طبقة Windows فيه هي نسخة معدلة (Fork) تضيف التبديل بين GPU/CPU:
[gelenmedya/gpui-pre-windows](https://github.com/gelenmedya/gpui-pre-windows).

</details>

<details>
<summary><b>متغيرات البيئة</b></summary>

| المتغير | التأثير |
|---|---|
| `RUSTYFILES_RENDERER` = `gpu` أو `cpu` أو `auto` | فرض مكان رسم النافذة |
| `RUSTYFILES_CONFIG_DIR` = مجلد | حفظ الإعدادات في مجلد آخر (للاستخدام المحمول) |
| `RUSTYFILES_MULTI_INSTANCE=1` | السماح بعدة نسخ في آن واحد (للاختبارات) |
| `RUSTYFILES_FRAME_LOG=1` | تسجيل أزمنة الإطارات |
| `RUSTYFILES_LOOK_TRACE=1` | تسجيل توقيتات DirectLook إلى stderr |
| `RUSTYFILES_MUTE=1` | DirectLook يعمل بلا صوت (للاختبارات) |

الإعدادات تُخزن في `%APPDATA%\rustyfiles\settings.toml`، وإعدادات DirectLook في `directlook.toml` بجانبها.

</details>

<details>
<summary><b>كيف صُنع</b></summary>

rustyfiles مكتوب بأدوات برمجة الذكاء الاصطناعي، وهذا ليس سراً. مطوّر واحد يقرر ما يُبنى
وكيف يجب أن يتصرف، ويجرّب كل تغيير على جهاز حقيقي (شاشتان، عمل يومي) و
يرفض ما لا يصمد. الذكاء الاصطناعي يكتب معظم الشيفرة؛ لكنه لا يقرر ما يُشحن.

ما يحفظ هذا الصدق:

- **الاختبارات.** أكثر من 4,000 اختبار آلي تعمل قبل دفع أي تغيير.
- **القياسات.** أرقام السرعة تأتي من اختبار مدمج في التطبيق (الإعدادات › اختبار السرعة)،
  ليستطيع أي شخص التحقق منها على جهازه.
- **البلاغات.** الأخطاء تأتي من الناس الذين يستخدمونه. كل مشكلة تحصل على جواب، والإصلاح يُصنع
  في العلن، ويُطلب من صاحب البلاغ تجربته قبل إغلاقها.
- **الشيفرة.** كلها هنا تحت رخصة MIT، لتُقرأ وتُحاكَم.

لماذا Rust: مدير الملفات يجب أن يبقى سريعاً مع 100,000 ملف في مجلد ويجب ألا يفقد بيانات أحد
أبداً. Rust يعطي السرعة دون جامع نفايات (Garbage Collector) ويستبعد فئات كاملة من الأعطال قبل أن
تُشحن. rustyfiles تطبيق جديد مكتوب من الصفر، وليس إعادة كتابة للمستكشف؛ يعمل بجانب
المستكشف ولا يغير شيئاً من Windows على القرص.

</details>

## الحالة

rustyfiles صغير العمر، ومؤلفه يستخدمه يومياً مكان المستكشف. تطبيق macOS نسخة تجريبية
أولى على النواة نفسها، ونسخة Linux تنمو على main. بلاغات الأخطاء وطلبات السحب (Pull Requests) مرحب بها.

## في الصحافة

- [مستكشف ملفات Windows يبدو مملاً بعد الانتقال إلى مدير الملفات المجاني مفتوح المصدر هذا](https://www.howtogeek.com/windows-file-explorer-boring-switching-to-free-open-source-file-manager/)، How-To Geek، ديسمبر 2026
- [RustyFiles لنظام Windows 11: بديل مستكشف الملفات يضيف لوحتين مزدوجتين ومعاينات سريعة وتحذيرات من البرمجيات الخبيثة](https://windowsforum.com/news/rustyfiles-for-windows-11-file-explorer-alternative-adds-dual-panes-fast-previews-and-malware-warnings.456774/)، WindowsForum، ديسمبر 2026

## مدرج في

- [AlternativeTo](https://alternativeto.net/software/rustyfiles/about/)، كبديل لمستكشف الملفات
- [Awesome GPUI](https://github.com/zed-industries/awesome-gpui#productivity)، في قسم الإنتاجية
- [Awesome Rust](https://github.com/rust-unofficial/awesome-rust#file-manager)، في قسم مدير الملفات
- [Scoop](https://scoop.sh)، من مخزنه الخاص (انظر [التثبيت](#التثبيت))
- [Homebrew](https://brew.sh)، من مخزنه الخاص (انظر [التثبيت](#التثبيت))

## المساهمون

أكثر من مئة شخص أرسلوا شيفرة إلى rustyfiles. أكثر من فعلوا حتى الآن: [oakawol](https://github.com/oakawol)، [denfry](https://github.com/denfry)، [ElectroUndead](https://github.com/ElectroUndead)، [pham-noah](https://github.com/pham-noah)، [MSedgeMC](https://github.com/MSedgeMC)، [NKrN2](https://github.com/NKrN2)، [jokwa135](https://github.com/jokwa135)، [ericplane](https://github.com/ericplane)، [EgeKayseri](https://github.com/EgeKayseri)، [RightFS](https://github.com/RightFS)، [Ruchir317](https://github.com/Ruchir317)، [JosueMeserom](https://github.com/JosueMeserom).

وجد هؤلاء مشاكل أمنية وأبلغوا عنها بسرية، لتُصلح قبل أن يعرف بها أي شخص آخر: [Ruchir317](https://github.com/Ruchir317)، [ericplane](https://github.com/ericplane)، [nqt-mnm](https://github.com/nqt-mnm)، [Liam-G](https://github.com/Liam-G)، [AlvistCruise](https://github.com/AlvistCruise)، [pmrochen](https://github.com/pmrochen).

كل من فتح مشكلة أو اختبر نسخة تجريبية أو أجاب أحداً على Discord هو جزء من هذا أيضاً. القائمة الكاملة على [GitHub](https://github.com/gelenmedya/rustyfiles/graphs/contributors).

## الداعمون

rustyfiles مجاني وسيبقى مجانياً. هؤلاء الناس يدعمون عمله على [GitHub Sponsors](https://github.com/sponsors/gelenmedya) و [Buy Me a Coffee](https://buymeacoffee.com/ozerguzel). شكراً لكم!

- [mul0095](https://github.com/mul0095)
- [nqt-mnm](https://github.com/nqt-mnm)

## شكر وتقدير

rustyfiles يقف على أعمال الآخرين، واستعار الكثير من الأفكار في الطريق.

[Files](https://github.com/files-community/Files) أظهر ما يمكن أن يكون عليه مدير الملفات العصري لنظام Windows.
كانت مجموعة ميزاته قائمة تحققنا، وإعداداته وتخطيطه شكّلا إعداداتنا وتخطيطنا، ومقاربته لاستبدال
المستكشف كمدير ملفات افتراضي وجّهت مقاربتنا. شكراً لمجتمع Files.

[GPUI](https://gpui.rs)، إطار واجهة محرر [Zed](https://github.com/zed-industries/zed)،
يرسم كل بكسل من rustyfiles على Windows على معالج الرسوميات ويجعل نافذة بهذه السرعة ممكنة. شكراً
لفريق Zed على بنائه ومشاركته، ولـ [Longbridge](https://github.com/longbridge/gpui-kit)
على gpui-kit، المكونات التي نبني عليها.

DirectLook يتبع فكرة Quick Look في macOS، و[QuickLook](https://github.com/QL-Win/QuickLook)
من Paddy Xu الذي جلبها إلى Windows أولاً. وتعلم rarchive صيغة RAR من مصدر UnRAR
لألكسندر روشال.

بُني بـ [windows-rs](https://github.com/microsoft/windows-rs) و [Velopack](https://velopack.io)
(التثبيت والتحديثات) وأيقونات [Lucide](https://lucide.dev) و [zip](https://github.com/zip-rs/zip2) و
[sevenz-rust2](https://github.com/hasenbanck/sevenz-rust) و [tar](https://github.com/alexcrichton/tar-rs) و
[notify](https://github.com/notify-rs/notify) والعديد من الحزم الأخرى. الصور تستخدم
[Bricolage Grotesque](https://github.com/ateliertriay/bricolage) من Atelier Triay و
[Instrument Sans](https://fonts.google.com/specimen/Instrument+Sans) و
[Doto](https://fonts.google.com/specimen/Doto).

## سياسة توقيع الشيفرة

توقيع شيفرة مجاني مقدم من [SignPath.io](https://about.signpath.io)، والشهادة من [SignPath Foundation](https://signpath.org).

فقط الملفات المبنية من هذا المستودع عبر سير عمل الإصدار في GitHub Actions هي الموقعة، وكل إصدار يُعتمد يدوياً قبل
توقيعه. البرامج التي تأتي من مشاريع أخرى وتُشحن مع rustyfiles ليست موقعة منا.

- أصحاب الالتزامات والمراجعون: [gelenmedya](https://github.com/gelenmedya). طلبات السحب من المساهمين الآخرين يراجعونها
  قبل دمجها.
- المعتمدون: [gelenmedya](https://github.com/gelenmedya).

الخصوصية: rustyfiles لا يملك أي تتبع (Telemetry). هذا البرنامج لن ينقل أي معلومات إلى أنظمة شبكية أخرى إلا إذا
طلب المستخدم أو الشخص المثبّت أو المشغّل ذلك صراحة. الاتصالات التي يمكنه إجراؤها، وكيفية إيقاف كل منها، مدرجة في
[سياسة الخصوصية](PRIVACY.md).

## الرخصة

MIT، انظر [LICENSE](LICENSE). نسخة GPUI المعدلة تحتفظ برخصة Apache-2.0 الخاصة بـ Zed في مستودعها الخاص.
