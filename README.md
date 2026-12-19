<p align="center">
  <a href="https://github.com/SurfacePHP/surface"><img src="docs/banner.svg" alt="SurfacePHP Screenshots" width="100%"></a>
</p>

<p align="center"><strong>Capture your app window as a PNG or block screenshots on sensitive screens.</strong></p>

<p align="center">
  <a href="https://packagist.org/packages/surfacephp/screenshots"><img alt="Packagist downloads" src="https://img.shields.io/packagist/dt/surfacephp/screenshots?style=flat-square&amp;logo=packagist"></a>
</p>

<p align="center">
  <a href="#installation">Installation</a> ·
  <a href="#usage">Usage</a> ·
  <a href="src/Screenshots.php">PHP API</a> ·
  <a href="https://github.com/SurfacePHP/surface/blob/main/docs/plugins.md">Plugin guide</a> ·
  <a href="LICENSE">MIT</a> ·
  <a href="#sponsors">Sponsors</a>
</p>

## Installation

```sh
composer require surfacephp/screenshots
```

Rebuild your Android app (API 33+).

The iOS development backend captures the app window to a temporary PNG.
iOS cannot prevent still screenshots: `protect()` reports an error and
`isProtected()` returns false. Recording privacy is a separate window API.

## Usage

Enable protection before showing private content. Disable it when leaving the screen.

```php
use Surface\Screenshots\Screenshots;

$protection = Screenshots::protect(true);
```

<details>
<summary>API notes and limitations</summary>

App window PNG capture and FLAG_SECURE protection. capture returns an app-private cache path on the device; delete it after use. Protected windows cannot be captured. No screen recording events.

- `Screenshots::protect(bool $enabled)`
- `Screenshots::isProtected()`
- `Screenshots::capture()`

</details>

## Sponsors

**Fully funded by [Layeron](https://layeron.dev).** · [Open Collective](https://opencollective.com/surfacephp) · [Become a sponsor](https://github.com/SurfacePHP/surface#sponsors)


## Desktop support

Desktop capture returns a private PNG path. On Linux the interactive XDG Screenshot portal may select the entire display and retain its own copy. On macOS use the window picker with Screen Recording permission. On Windows PrintWindow captures the app window; GPU surfaces may be blank. No capture protection. Delete sensitive PNGs when finished.
