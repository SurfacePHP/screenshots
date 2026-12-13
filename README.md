# surfacephp/screenshots

App window PNG capture and FLAG_SECURE protection. capture returns an app-private cache path on the device; delete it after use. Protected windows cannot be captured. No screen recording events.

Android 13+ · MIT. Install from a private Composer repository and rebuild the app.
Each call returns a `Surface\NativeRequest`; handle errors and cancellation.

```php
use Surface\Screenshots\Screenshots;
```

- `Screenshots::protect(bool $enabled)`
- `Screenshots::isProtected()`
- `Screenshots::capture()`
