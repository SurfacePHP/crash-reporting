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
        if (strlen($dsn) > 2048
            || !preg_match('~\Ahttps://[a-zA-Z0-9]+@([a-zA-Z0-9.-]{1,253})(?::([1-9][0-9]{0,4}))?/[0-9]+\z~', $dsn, $parts)
            || (int) ($parts[2] ?? 443) > 65535 || str_ends_with($parts[1], '.')
            || !filter_var($parts[1], FILTER_VALIDATE_DOMAIN, FILTER_FLAG_HOSTNAME)) {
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
