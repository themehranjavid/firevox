# Firefox VPN Bridge 1.0.0

- رابط دسکتاپ مبتنی بر Rust و egui
- ورود فایل WireGuard `.conf`
- بررسی ساختار ابتدایی و وجود مسیر full-tunnel در AllowedIPs
- نصب/حذف سرویس تونل با WireGuard for Windows
- بررسی وضعیت سرویس
- ساخت خودکار خروجی Windows x64 از طریق GitHub Actions
- اسکریپت ساخت محلی PowerShell

محدودیت‌های مهم:
- به فایل کانفیگ معتبر WireGuard و برنامه رسمی WireGuard for Windows نیاز دارد.
- VPN داخلی Firefox را استخراج یا به WireGuard تبدیل نمی‌کند.
- IP عمومی و DNS leak را تست نمی‌کند.
- Kill Switch مستقل و قابل تنظیم در این برنامه پیاده‌سازی نشده است؛ قواعد امنیتی تونل به WireGuard for Windows واگذار شده‌اند.
- خروجی اجرایی در این محیط کامپایل نشده و باید با Rust روی ویندوز یا GitHub Actions ساخته شود.
