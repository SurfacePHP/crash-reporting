<?php

declare(strict_types=1);

namespace Surface\CrashReporting;

use InvalidArgumentException;
use Surface\Native;
use Surface\NativeRequest;

final class CrashReporting
{
    public static function enable(string $dsn): NativeRequest
    {
        if (!preg_match('~\Ahttps://[a-zA-Z0-9]+@[a-zA-Z0-9.-]+/[0-9]+\z~', $dsn)) {
            throw new InvalidArgumentException('Expected a public HTTPS Sentry DSN.');
        }
        return Native::request('crash_reporting', 'enable', compact('dsn'));
    }

    public static function capture(\Throwable $error): NativeRequest
    {
        $type = preg_replace('/@.*/s', '', $error::class);
        $file = basename($error->getFile());
        $line = $error->getLine();
        return Native::request('crash_reporting', 'capture', compact('type', 'file', 'line'));
    }

    public static function disable(): NativeRequest
    {
        return Native::request('crash_reporting', 'disable');
    }
}
