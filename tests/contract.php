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
    $args = json_decode($payload, true, flags: JSON_THROW_ON_ERROR);
    if ($op === 'capture' && (array_keys($args) !== ['type', 'file', 'line']
        || $args['file'] !== basename(__FILE__) || $args['type'] !== 'RuntimeException' || $args['line'] <= 0)) {
        throw new LogicException('Unexpected exception payload');
    }
    return '{"ok":true,"value":null}';
}

CrashReporting::enable('https://abc123@example.org/1');
CrashReporting::enable('https://abc123@127.0.0.1:8443/1');
CrashReporting::capture(new RuntimeException('not sent'));
CrashReporting::disable();
foreach (['http://example.com', 'https://user:secret@example.org/2', 'https://k@host:0/1',
    'https://k@host:65536/1', 'https://k@host:0443/1', 'https://k@host./1',
    'https://k@b..c/1', 'https://k@-demo.org/23', 'https://k@example.org/1#'] as $invalid) {
    try {
        CrashReporting::enable($invalid);
        throw new LogicException('Invalid input accepted');
    } catch (InvalidArgumentException) {
    }
}

echo "CrashReporting contract passed\n";
