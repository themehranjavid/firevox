# Firefox VPN Bridge — نسخه اولیه 0.1

نرم‌افزار آزمایشی ویندوز برای مدیریت یک تونل WireGuard سراسری با رابط Rust/egui.

## نکته مهم
این پروژه اتصال داخلی Firefox را استخراج یا به WireGuard تبدیل نمی‌کند. برای کارکرد، به فایل کانفیگ معتبر WireGuard (`.conf`) از یک ارائه‌دهنده VPN یا سرور شخصی نیاز دارید.

## پیش‌نیازها
- Windows 10/11 x64
- Rust stable و Cargo
- WireGuard for Windows نصب‌شده از وب‌سایت رسمی
- فایل کانفیگ WireGuard با `[Interface]` و `[Peer]`

## اجرا
PowerShell را با **Run as administrator** باز کنید:

```powershell
cargo run --release
```

یا فایل اجرایی ساخته‌شده در `target\release\firefox-vpn-bridge.exe` را با دسترسی Administrator اجرا کنید.

## ساخت
```powershell
cargo build --release
```

## استفاده
1. WireGuard for Windows را از منبع رسمی نصب کنید.
2. برنامه را با دسترسی Administrator اجرا کنید.
3. مسیر `wireguard.exe` را در صورت نیاز اصلاح کنید.
4. روی `Import .conf` بزنید و کانفیگ را انتخاب کنید.
5. برای Full Tunnel، مقدار `AllowedIPs` در Peer باید شامل `0.0.0.0/0` و/یا `::/0` باشد.
6. روی Connect بزنید؛ سپس با Refresh status وضعیت سرویس را بررسی کنید.
7. برای قطع اتصال، Disconnect را بزنید.

## امنیت و محدودیت‌های نسخه 0.1
- برنامه عمداً کانفیگ فاقد مسیر پیش‌فرض را برای اتصال سراسری رد می‌کند.
- رفتار Kill Switch و Route توسط WireGuard for Windows مدیریت می‌شود؛ برای یک Peer با `AllowedIPs` شامل `/0`، کلاینت WireGuard قواعد فایروال ضد نشت را اعمال می‌کند.
- نسخه فعلی هنوز اندازه‌گیری IP عمومی، تست DNS، auto-reconnect، مدیریت چند پروفایل، بسته‌بندی نصب‌کننده و امضای کد ندارد.
- فایل کانفیگ حاوی PrivateKey است. آن را برای هیچ‌کس ارسال نکنید. نسخه اولیه فایل را در پوشه ProgramData کپی می‌کند و تلاش می‌کند ACL را محدود کند؛ برای انتشار نهایی باید رمزنگاری DPAPI و مدیریت دقیق مجوزها اضافه شود.
- قبل از اتصال، مطمئن شوید که کانفیگ از ارائه‌دهنده مورد اعتماد است. اگر کانفیگ فقط IPv4 یا فقط IPv6 را تونل کند، ترافیک خانواده دیگر ممکن است از مسیر عادی خارج شود؛ هر دو را بررسی کنید.

## معماری
رابط و orchestration با Rust/egui است. انتقال بسته‌ها و مدیریت درایور به WireGuard for Windows سپرده شده است تا از پیاده‌سازی رمزنگاری یا درایور شبکه اختصاصی و پرریسک جلوگیری شود.


## ساخت بسته انتشار
در PowerShell:
```powershell
Set-ExecutionPolicy -Scope Process Bypass
.\build-release.ps1
```
برای ساخت خودکار روی GitHub، پروژه را به یک مخزن منتقل کنید و workflow با نام `Build Windows release` را از تب Actions اجرا کنید یا تگ نسخه‌ای مانند `v1.0.0` بسازید.

## وضعیت انتشار
این بسته شامل سورس نسخه 1.0.0 و گردش‌کار ساخت ویندوز است. فایل اجرایی از قبل داخل ZIP نیست؛ ساخت محلی یا اجرای GitHub Actions لازم است. این سورس در این محیط با Rust/Windows compiler کامپایل و تست عملی نشده است.
