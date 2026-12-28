<div dir="rtl">

<p align="center"><a href="https://github.com/bbirdg/BirdBar/raw/main/docs/images/film.avif"><picture><source srcset="docs/images/film.avif" type="image/avif"><img src="docs/images/dark.png" width="100%" alt="BirdBar أثناء العمل: استخدام الذكاء الاصطناعي وقائمة من Spotify وصورة تُفلت على الرسام، ثم المعالج وكرت الشاشة معاً في المظهر الفاتح، والعربية"></picture></a></p>
<h1 align="center">BirdBar</h1>
<p align="center" dir="rtl">شريط زجاجي عائم لويندوز 11، بدل شريط المهام.<br>مجاني، مفتوح المصدر، بدون حساب وبدون تتبّع.</p>
<p align="center"><a href="https://github.com/bbirdg/BirdBar/releases/latest/download/BirdBar-Setup.exe"><img src="docs/images/download-ar.png" height="76" alt="حمّل BirdBar مجاناً لويندوز 11"></a></p>
<p align="center" dir="rtl"><b>من الموبايل؟</b> افتح هذا الرابط من الكمبيوتر: <b>bbgam.es/WinBar</b></p>

<h2 dir="rtl">التثبيت</h2>

<p align="center"><img src="docs/images/install-ar.png" width="100%" alt="1 حمّل الملف وافتحه. 2 اضغط More info ثم Run anyway. 3 جاهز."></p>

<p dir="rtl">إذا ظهرت رسالة <b>Windows protected your PC</b>، اضغط <b>More info</b> ثم <b>Run anyway</b>. تظهر لأن الملف غير موقّع بشهادة مدفوعة.</p>

<table dir="rtl">
<tr><td><b>التحديث</b></td><td>يخبرك الشريط، وتثبّته بضغطة واحدة. من 1.0.0 ثبّته يدوياً هذه المرة فقط</td></tr>
<tr><td><b>اللغة العربية</b></td><td dir="ltr" align="right">Settings → General → Language → العربية</td></tr>
<tr><td><b>الإغلاق</b></td><td>زر الماوس الأيمن على الساعة، ثم <b>إنهاء (Quit)</b></td></tr>
<tr><td><b>الحذف</b></td><td dir="ltr" align="right">Settings → Apps → Installed apps → BirdBar</td></tr>
<tr><td><b>اختفى شريط ويندوز؟</b></td><td>شغّل <code>birdbar.exe --restore</code></td></tr>
</table>

<h2 dir="rtl">وماذا عن Smooth؟</h2>

<p dir="rtl">BirdBar مبني على <b><a href="https://github.com/fursonek/smooth">Smooth</a></b>، البرنامج الذي في الفيديو. الفكرة والزجاج وأغلب الكود لصاحبه fursonek والمساهمين معه. عندما جرّبته حذفه Windows Defender من جهازي، فعملت نسختي منه.</p>

<p dir="rtl"><b>لماذا حذفه؟</b> على الأغلب <a href="https://github.com/fursonek/smooth/issues/71">إنذار خاطئ</a>. جرّبت BirdBar مع Defender ولم يعترض عليه.</p>

<p align="center"><a href="https://github.com/fursonek/smooth"><b>صفحة Smooth، المشروع الأصلي</b></a> · <a href="README.md">English</a></p>

## ما الجديد؟

- **استخدام الذكاء الاصطناعي** على الشريط: كم بقي لك في Claude وChatGPT Codex وAntigravity، ويمكنه بدء ساعاتك الخمس مبكراً
- **قوائمك في Spotify** تُفتح من المشغّل، حتى من دون Premium
- **حرارة** المعالج والأقراص
- **ادمج أجزاء الشريط** في جزء واحد، مثل المعالج وكرت الشاشة
- **تنبيهات الجهاز:** قرص فيه مشكلة أو ساخن، مساحة قليلة، شاشة أبطأ مما تستطيع
- **بحث** في الإعدادات، وشعار جديد

[كل التغييرات](CHANGELOG.md)

## ماذا أضفت؟

- **العربية** من اليمين إلى اليسار، وفي البحث والمواعيد والمؤقتات أيضاً
- **لغة الكيبورد** على الشريط، وتتغير بضغطة واحدة
- **الشاشات الأخرى فقط** إذا أردت، ويبقى شريط ويندوز على الرئيسية
- **كرت الشاشة ودرجات الحرارة** وسرعة المعالج والمراوح
- **يصبح شفافاً** فوق نافذتك، وتمر الضغطة من خلاله
- **استخدام الذكاء الاصطناعي وقوائم Spotify وتنبيهات الجهاز** ودمج أجزاء الشريط
- **قائمة ما نسخته** مشفّرة، أما الصور فتُحفظ كملفات عادية
- **ما حذفته:** نشاط GitHub، ورموز الدخول من الإشعارات، وأغلب اللغات

![BirdBar بالعربي](docs/images/arabic.png)
![البحث والحافظة والإعدادات وصوت كل برنامج والطقس](docs/images/more.png)

## هل هو آمن؟

يبني GitHub كل الملفات من الكود الموجود هنا، وتجد بصماتها في `SHA256SUMS.txt`.

بياناتك تبقى على جهازك في `%LOCALAPPDATA%\BirdBar`. يسأل البرنامج GitHub مرة في اليوم عن إصدار جديد، ويمكنك إيقاف ذلك. الطقس والتقويمات تتصل بالإنترنت إذا أضفتها أنت، وصور القوائم تأتي من Spotify. أما استخدام الذكاء الاصطناعي فتقرؤه أداة كل خدمة على جهازك، ولا يرى BirdBar بيانات دخولك.

حرارة المعالج تحتاج برنامج التشغيل [PawnIO](https://pawnio.eu)، ولا يثبّته BirdBar إلا إذا طلبت ذلك. هذه الميزة تجريبية: إذا اعترض برنامج مكافحة الغش في لعبة، احذف PawnIO من التطبيقات المثبتة في إعدادات ويندوز. وإذا كان [HWiNFO](https://www.hwinfo.com) يعمل فلا حاجة إليه.

> **لا تلصق أبداً أمراً من تعليق في PowerShell بحجة «إصلاح» BirdBar أو Smooth.** هذه التعليقات برامج ضارة.

## الرخصة

[GNU GPL 3](LICENSE) مثل Smooth، والخطوط برخصة [SIL Open Font License](crates/shell/res/fonts). اسم BlackBird وشعاره غير مشمولين.

الطقس من [Open-Meteo](https://open-meteo.com) (CC BY 4.0). المشروع غير تابع لمايكروسوفت ولا لأصحاب Smooth.

</div>
