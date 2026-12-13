<?php

declare(strict_types=1);

namespace Surface\Screenshots;

use Surface\Native;
use Surface\NativeRequest;

final class Screenshots
{
    public static function protect(bool $enabled): NativeRequest
    {
        return Native::request('screenshots', 'protect', compact('enabled'));
    }

    public static function isProtected(): NativeRequest
    {
        return Native::request('screenshots', 'isProtected');
    }

    public static function capture(): NativeRequest
    {
        return Native::request('screenshots', 'capture');
    }
}
