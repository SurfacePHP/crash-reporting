<?php

declare(strict_types=1);

use Surface\CrashReporting\CrashReporting;

require ($argv[1] ?? dirname(__DIR__) . '/vendor/autoload.php');
require_once dirname(__DIR__) . '/src/CrashReporting.php';

function surface_native_call(string $plugin, string $op, string $payload): string
{
    if ($plugin !== 'crash_reporting' || $op === 'poll') {
        throw new LogicException('Unexpected route');
    }
    json_decode($payload, true, flags: JSON_THROW_ON_ERROR);
    return '{"ok":true,"value":null}';
}

CrashReporting::enable('https://abc123@example.org/1');
CrashReporting::capture(new RuntimeException('not sent'));
try {
    CrashReporting::enable('http://example.com');
    throw new LogicException('Invalid input accepted');
} catch (InvalidArgumentException) {
}

echo "CrashReporting contract passed\n";
