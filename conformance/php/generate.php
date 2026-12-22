<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Composer\InstalledVersions;
use Sabberworm\CSS\Comment\Comment;
use Sabberworm\CSS\Comment\Commentable;
use Sabberworm\CSS\CSSList\AtRuleBlockList;
use Sabberworm\CSS\CSSList\CSSBlockList;
use Sabberworm\CSS\CSSList\CSSList;
use Sabberworm\CSS\CSSList\CSSListItem;
use Sabberworm\CSS\CSSList\Document;
use Sabberworm\CSS\CSSList\KeyFrame;
use Sabberworm\CSS\OutputFormat;
use Sabberworm\CSS\Parser;
use Sabberworm\CSS\Parsing\OutputException;
use Sabberworm\CSS\Parsing\SourceException;
use Sabberworm\CSS\Parsing\UnexpectedEOFException;
use Sabberworm\CSS\Parsing\UnexpectedTokenException;
use Sabberworm\CSS\Property\AtRuleStatement;
use Sabberworm\CSS\Property\Charset;
use Sabberworm\CSS\Property\CSSNamespace;
use Sabberworm\CSS\Property\Declaration;
use Sabberworm\CSS\Property\Import;
use Sabberworm\CSS\Property\KeyframeSelector;
use Sabberworm\CSS\Property\Selector;
use Sabberworm\CSS\Property\Selector\Combinator;
use Sabberworm\CSS\Property\Selector\CompoundSelector;
use Sabberworm\CSS\Property\Selector\SpecificityCalculator;
use Sabberworm\CSS\RuleSet\AtRuleSet;
use Sabberworm\CSS\RuleSet\DeclarationBlock;
use Sabberworm\CSS\RuleSet\RuleSet;
use Sabberworm\CSS\Settings;
use Sabberworm\CSS\Value\CalcFunction;
use Sabberworm\CSS\Value\CalcRuleValueList;
use Sabberworm\CSS\Value\Color;
use Sabberworm\CSS\Value\CSSFunction;
use Sabberworm\CSS\Value\CSSString;
use Sabberworm\CSS\Value\LineName;
use Sabberworm\CSS\Value\RuleValueList;
use Sabberworm\CSS\Value\Size;
use Sabberworm\CSS\Value\URL;
use Sabberworm\CSS\Value\Value;
use Sabberworm\CSS\Value\ValueList;

date_default_timezone_set('UTC');

$casesDir = dirname(__DIR__) . '/cases';
$fixturesDir = dirname(__DIR__) . '/fixtures';

if (!is_dir($fixturesDir)) {
    mkdir($fixturesDir, 0777, true);
}

/**
 * @param list<Comment> $comments
 * @return list<array<string, mixed>>
 */
function encodeComments(array $comments): array
{
    $out = [];
    foreach ($comments as $comment) {
        $out[] = [
            'type' => 'Comment',
            'line' => $comment->getLineNumber(),
            'text' => $comment->getComment(),
        ];
    }
    return $out;
}

/**
 * @return array<string, mixed>
 */
function encodeSelector(Selector $selector): array
{
    $components = [];
    foreach ($selector->getComponents() as $component) {
        if ($component instanceof CompoundSelector) {
            $components[] = [
                'type' => 'CompoundSelector',
                'value' => $component->getValue(),
                'specificity' => $component->getSpecificity(),
            ];
        } elseif ($component instanceof Combinator) {
            $components[] = [
                'type' => 'Combinator',
                'value' => $component->getValue(),
            ];
        } else {
            throw new RuntimeException('Unsupported selector component: ' . get_class($component));
        }
    }

    return [
        'type' => $selector instanceof KeyframeSelector ? 'KeyframeSelector' : 'Selector',
        'specificity' => $selector->getSpecificity(),
        'components' => $components,
    ];
}

/**
 * @param Value|string|null $value
 * @return array<string, mixed>|null
 */
function encodeValue($value): ?array
{
    if ($value === null) {
        return null;
    }
    if (is_string($value)) {
        return [
            'type' => 'String',
            'value' => $value,
        ];
    }
    if ($value instanceof Size) {
        return [
            'type' => 'Size',
            'line' => $value->getLineNumber(),
            // JSON has no infinity or NaN; PHP prints them in upper case.
            'size' => is_finite($value->getSize()) ? $value->getSize() : (string) $value->getSize(),
            'unit' => $value->getUnit(),
            'is_color_component' => $value->isColorComponent(),
            'is_size' => $value->isSize(),
            'is_relative' => $value->isRelative(),
        ];
    }
    if ($value instanceof CSSString) {
        return [
            'type' => 'CSSString',
            'line' => $value->getLineNumber(),
            'string' => $value->getString(),
        ];
    }
    if ($value instanceof URL) {
        return [
            'type' => 'URL',
            'line' => $value->getLineNumber(),
            'url' => encodeValue($value->getURL()),
        ];
    }
    if ($value instanceof Color) {
        $components = [];
        foreach ($value->getColor() as $key => $component) {
            $components[] = [
                'key' => (string) $key,
                'value' => encodeValue($component),
            ];
        }
        return [
            'type' => 'Color',
            'line' => $value->getLineNumber(),
            'mode' => $value->getColorDescription(),
            'components' => $components,
        ];
    }
    if ($value instanceof CalcFunction) {
        $components = [];
        foreach ($value->getListComponents() as $component) {
            $components[] = encodeValue($component);
        }
        return [
            'type' => 'CalcFunction',
            'line' => $value->getLineNumber(),
            'name' => $value->getName(),
            'separator' => $value->getListSeparator(),
            'components' => $components,
        ];
    }
    if ($value instanceof CSSFunction) {
        $components = [];
        foreach ($value->getListComponents() as $component) {
            $components[] = encodeValue($component);
        }
        return [
            'type' => 'CSSFunction',
            'line' => $value->getLineNumber(),
            'name' => $value->getName(),
            'separator' => $value->getListSeparator(),
            'components' => $components,
        ];
    }
    if ($value instanceof LineName) {
        return [
            'type' => 'LineName',
            'line' => $value->getLineNumber(),
            'components' => array_values($value->getListComponents()),
        ];
    }
    if ($value instanceof CalcRuleValueList) {
        $components = [];
        foreach ($value->getListComponents() as $component) {
            $components[] = encodeValue($component);
        }
        return [
            'type' => 'CalcRuleValueList',
            'line' => $value->getLineNumber(),
            'separator' => $value->getListSeparator(),
            'components' => $components,
        ];
    }
    if ($value instanceof RuleValueList) {
        $components = [];
        foreach ($value->getListComponents() as $component) {
            $components[] = encodeValue($component);
        }
        return [
            'type' => 'RuleValueList',
            'line' => $value->getLineNumber(),
            'separator' => $value->getListSeparator(),
            'components' => $components,
        ];
    }

    throw new RuntimeException('Unsupported value class: ' . get_class($value));
}

/**
 * @return array<string, mixed>
 */
function encodeDeclaration(Declaration $decl): array
{
    return [
        'type' => 'Declaration',
        'line' => $decl->getLineNumber(),
        'column' => $decl->getColumnNumber(),
        'comments' => encodeComments($decl->getComments()),
        'property' => $decl->getPropertyName(),
        'value' => encodeValue($decl->getValue()),
        'important' => $decl->getIsImportant(),
    ];
}

/**
 * @return array<string, mixed>
 */
function encodeListItem(CSSListItem $item): array
{
    if ($item instanceof Document) {
        return [
            'type' => 'Document',
            'line' => $item->getLineNumber(),
            'comments' => encodeComments($item->getComments()),
            'contents' => array_values(array_map('encodeListItem', $item->getContents())),
        ];
    }
    if ($item instanceof Charset) {
        return [
            'type' => 'Charset',
            'line' => $item->getLineNumber(),
            'comments' => encodeComments($item->getComments()),
            'charset' => $item->getCharset(),
        ];
    }
    if ($item instanceof Import) {
        return [
            'type' => 'Import',
            'line' => $item->getLineNumber(),
            'comments' => encodeComments($item->getComments()),
            'location' => encodeValue($item->getLocation()),
            'media_query' => $item->getMediaQuery(),
        ];
    }
    if ($item instanceof CSSNamespace) {
        return [
            'type' => 'CSSNamespace',
            'line' => $item->getLineNumber(),
            'comments' => encodeComments($item->getComments()),
            'prefix' => $item->getPrefix(),
            'url' => encodeValue($item->getUrl()),
        ];
    }
    if ($item instanceof AtRuleStatement) {
        return [
            'type' => 'AtRuleStatement',
            'line' => $item->getLineNumber(),
            'comments' => encodeComments($item->getComments()),
            'name' => $item->atRuleName(),
            'arguments' => $item->atRuleArgs(),
        ];
    }
    if ($item instanceof AtRuleBlockList) {
        return [
            'type' => 'AtRuleBlockList',
            'line' => $item->getLineNumber(),
            'comments' => encodeComments($item->getComments()),
            'name' => $item->atRuleName(),
            'arguments' => $item->atRuleArgs(),
            'contents' => array_values(array_map('encodeListItem', $item->getContents())),
        ];
    }
    if ($item instanceof KeyFrame) {
        return [
            'type' => 'KeyFrame',
            'line' => $item->getLineNumber(),
            'comments' => encodeComments($item->getComments()),
            'vendor_keyframe' => $item->getVendorKeyFrame(),
            'animation_name' => $item->getAnimationName(),
            'contents' => array_values(array_map('encodeListItem', $item->getContents())),
        ];
    }
    if ($item instanceof AtRuleSet) {
        return [
            'type' => 'AtRuleSet',
            'line' => $item->getLineNumber(),
            'comments' => encodeComments($item->getComments()),
            'name' => $item->atRuleName(),
            'arguments' => $item->atRuleArgs(),
            'declarations' => array_values(array_map('encodeDeclaration', $item->getDeclarations())),
        ];
    }
    if ($item instanceof DeclarationBlock) {
        return [
            'type' => 'DeclarationBlock',
            'line' => $item->getLineNumber(),
            'comments' => encodeComments($item->getComments()),
            'selectors' => array_values(array_map('encodeSelector', $item->getSelectors())),
            'declarations' => array_values(array_map('encodeDeclaration', $item->getDeclarations())),
        ];
    }
    if ($item instanceof RuleSet) {
        return [
            'type' => 'RuleSet',
            'line' => $item->getLineNumber(),
            'comments' => encodeComments($item->getComments()),
            'declarations' => array_values(array_map('encodeDeclaration', $item->getDeclarations())),
        ];
    }

    throw new RuntimeException('Unsupported list item: ' . get_class($item));
}

/**
 * @return array<string, mixed>
 */
function encodeError(Throwable $e): array
{
    $shortClass = (new ReflectionClass($e))->getShortName();
    $line = $e instanceof SourceException ? $e->getLineNumber() : null;
    return [
        'ok' => false,
        'error_class' => $shortClass,
        'line' => $line,
        'message' => $e->getMessage(),
    ];
}

/**
 * @param array<string, mixed> $cfg
 */
function buildSettings(array $cfg): Settings
{
    $settings = Settings::create();
    if (array_key_exists('lenient', $cfg)) {
        if ($cfg['lenient'] === false) {
            $settings->beStrict();
        } else {
            $settings->withLenientParsing(true);
        }
    }
    if (array_key_exists('default_charset', $cfg)) {
        $settings->withDefaultCharset((string) $cfg['default_charset']);
    }
    if (array_key_exists('multibyte', $cfg)) {
        $settings->withMultibyteSupport((bool) $cfg['multibyte']);
    }
    return $settings;
}

/**
 * @param array<string, mixed> $cfg
 */
function buildOutputFormat(array $cfg): OutputFormat
{
    $preset = $cfg['preset'] ?? 'default';
    if ($preset === 'compact') {
        $fmt = OutputFormat::createCompact();
    } elseif ($preset === 'pretty') {
        $fmt = OutputFormat::createPretty();
    } else {
        $fmt = OutputFormat::create();
    }

    if (array_key_exists('string_quoting_type', $cfg)) {
        $fmt->setStringQuotingType((string) $cfg['string_quoting_type']);
    }
    if (array_key_exists('rgb_hash_notation', $cfg)) {
        $fmt->setRGBHashNotation((bool) $cfg['rgb_hash_notation']);
    }
    if (array_key_exists('semicolon_after_last_rule', $cfg)) {
        $fmt->setSemicolonAfterLastRule((bool) $cfg['semicolon_after_last_rule']);
    }
    if (array_key_exists('space_after_rule_name', $cfg)) {
        $fmt->setSpaceAfterRuleName((string) $cfg['space_after_rule_name']);
    }
    if (array_key_exists('space_before_rules', $cfg)) {
        $fmt->setSpaceBeforeRules((string) $cfg['space_before_rules']);
    }
    if (array_key_exists('space_after_rules', $cfg)) {
        $fmt->setSpaceAfterRules((string) $cfg['space_after_rules']);
    }
    if (array_key_exists('space_between_rules', $cfg)) {
        $fmt->setSpaceBetweenRules((string) $cfg['space_between_rules']);
    }
    if (array_key_exists('space_before_blocks', $cfg)) {
        $fmt->setSpaceBeforeBlocks((string) $cfg['space_before_blocks']);
    }
    if (array_key_exists('space_after_blocks', $cfg)) {
        $fmt->setSpaceAfterBlocks((string) $cfg['space_after_blocks']);
    }
    if (array_key_exists('space_between_blocks', $cfg)) {
        $fmt->setSpaceBetweenBlocks((string) $cfg['space_between_blocks']);
    }
    if (array_key_exists('before_at_rule_block', $cfg)) {
        $fmt->setBeforeAtRuleBlock((string) $cfg['before_at_rule_block']);
    }
    if (array_key_exists('after_at_rule_block', $cfg)) {
        $fmt->setAfterAtRuleBlock((string) $cfg['after_at_rule_block']);
    }
    if (array_key_exists('space_before_selector_separator', $cfg)) {
        $fmt->setSpaceBeforeSelectorSeparator((string) $cfg['space_before_selector_separator']);
    }
    if (array_key_exists('space_after_selector_separator', $cfg)) {
        $fmt->setSpaceAfterSelectorSeparator((string) $cfg['space_after_selector_separator']);
    }
    if (array_key_exists('space_around_selector_combinator', $cfg)) {
        $fmt->setSpaceAroundSelectorCombinator((string) $cfg['space_around_selector_combinator']);
    }
    if (array_key_exists('space_before_list_argument_separator', $cfg)) {
        $fmt->setSpaceBeforeListArgumentSeparator((string) $cfg['space_before_list_argument_separator']);
    }
    if (array_key_exists('space_before_list_argument_separators', $cfg)) {
        $fmt->setSpaceBeforeListArgumentSeparators($cfg['space_before_list_argument_separators']);
    }
    if (array_key_exists('space_after_list_argument_separator', $cfg)) {
        $fmt->setSpaceAfterListArgumentSeparator((string) $cfg['space_after_list_argument_separator']);
    }
    if (array_key_exists('space_after_list_argument_separators', $cfg)) {
        $fmt->setSpaceAfterListArgumentSeparators($cfg['space_after_list_argument_separators']);
    }
    if (array_key_exists('space_before_opening_brace', $cfg)) {
        $fmt->setSpaceBeforeOpeningBrace((string) $cfg['space_before_opening_brace']);
    }
    if (array_key_exists('before_declaration_block', $cfg)) {
        $fmt->setBeforeDeclarationBlock((string) $cfg['before_declaration_block']);
    }
    if (array_key_exists('after_declaration_block_selectors', $cfg)) {
        $fmt->setAfterDeclarationBlockSelectors((string) $cfg['after_declaration_block_selectors']);
    }
    if (array_key_exists('after_declaration_block', $cfg)) {
        $fmt->setAfterDeclarationBlock((string) $cfg['after_declaration_block']);
    }
    if (array_key_exists('indentation', $cfg)) {
        $fmt->setIndentation((string) $cfg['indentation']);
    }
    if (array_key_exists('indent_with_tabs', $cfg)) {
        $fmt->indentWithTabs((int) $cfg['indent_with_tabs']);
    }
    if (array_key_exists('indent_with_spaces', $cfg)) {
        $fmt->indentWithSpaces((int) $cfg['indent_with_spaces']);
    }
    if (array_key_exists('ignore_exceptions', $cfg)) {
        $fmt->setIgnoreExceptions((bool) $cfg['ignore_exceptions']);
    }
    if (($cfg['be_lenient'] ?? false) === true) {
        $fmt->beLenient();
    }
    if (array_key_exists('render_comments', $cfg)) {
        $fmt->setRenderComments((bool) $cfg['render_comments']);
    }

    return $fmt;
}

/**
 * @param array<string, mixed> $spec
 * @return Value|string|null
 */
function buildValue(array $spec)
{
    $type = $spec['type'] ?? 'String';
    switch ($type) {
        case 'String':
            return (string) $spec['value'];
        case 'Size':
            return new Size(
                $spec['size'],
                $spec['unit'] ?? null,
                (bool) ($spec['is_color_component'] ?? false)
            );
        case 'CSSString':
            return new CSSString((string) $spec['string']);
        case 'URL':
            return new URL(new CSSString((string) $spec['url']));
        case 'Color':
            $map = [];
            foreach ($spec['components'] as $pair) {
                $map[$pair['key']] = buildValue($pair['value']);
            }
            return new Color($map);
        case 'CSSFunction':
            $args = [];
            foreach ($spec['components'] as $c) {
                $args[] = buildValue($c);
            }
            return new CSSFunction((string) $spec['name'], $args, (string) ($spec['separator'] ?? ','));
        case 'RuleValueList':
            $list = new RuleValueList((string) ($spec['separator'] ?? ','));
            foreach ($spec['components'] as $c) {
                $list->addListComponent(buildValue($c));
            }
            return $list;
        default:
            throw new RuntimeException("Unknown value builder type: {$type}");
    }
}

/**
 * @param array<string, mixed> $spec
 */
function buildDeclaration(array $spec): Declaration
{
    $decl = new Declaration(
        (string) $spec['property'],
        isset($spec['line']) ? (int) $spec['line'] : null,
        isset($spec['column']) ? (int) $spec['column'] : null
    );
    if (array_key_exists('value', $spec) && $spec['value'] !== null) {
        $decl->setValue(buildValue($spec['value']));
    }
    if (array_key_exists('important', $spec)) {
        $decl->setIsImportant((bool) $spec['important']);
    }
    if (isset($spec['comments'])) {
        $comments = [];
        foreach ($spec['comments'] as $text) {
            $comments[] = new Comment((string) $text);
        }
        $decl->setComments($comments);
    }
    return $decl;
}

/**
 * @param array<string, mixed> $spec
 */
function buildListItem(array $spec): CSSListItem
{
    $type = $spec['type'];
    switch ($type) {
        case 'Charset':
            return new Charset(new CSSString((string) $spec['charset']));
        case 'Import':
            return new Import(new URL(new CSSString((string) $spec['url'])), $spec['media_query'] ?? null);
        case 'CSSNamespace':
            $url = ($spec['url_as_string'] ?? false)
                ? new CSSString((string) $spec['url'])
                : new URL(new CSSString((string) $spec['url']));
            return new CSSNamespace($url, $spec['prefix'] ?? null);
        case 'AtRuleStatement':
            return new AtRuleStatement((string) $spec['name'], (string) ($spec['arguments'] ?? ''));
        case 'DeclarationBlock':
            $block = new DeclarationBlock();
            if (isset($spec['selectors'])) {
                $block->setSelectors($spec['selectors']);
            }
            foreach ($spec['declarations'] ?? [] as $declSpec) {
                $block->addDeclaration(buildDeclaration($declSpec));
            }
            return $block;
        default:
            throw new RuntimeException("Unknown list item builder type: {$type}");
    }
}

/**
 * @param array<string, mixed> $action
 */
function applyMutation(Document $doc, array $action): void
{
    $kind = $action['action'];
    switch ($kind) {
        case 'append_item':
            $doc->append(buildListItem($action['item']));
            break;
        case 'prepend_item':
            $doc->prepend(buildListItem($action['item']));
            break;
        case 'insert_before_index':
            $contents = array_values($doc->getContents());
            $sibling = $contents[(int) $action['index']];
            $doc->insertBefore(buildListItem($action['item']), $sibling);
            break;
        case 'remove_index':
            $contents = array_values($doc->getContents());
            $doc->remove($contents[(int) $action['index']]);
            break;
        case 'replace_index':
            $contents = array_values($doc->getContents());
            $newItems = array_map('buildListItem', $action['items']);
            $doc->replace($contents[(int) $action['index']], count($newItems) === 1 ? $newItems[0] : $newItems);
            break;
        case 'splice':
            $replacement = isset($action['items']) ? array_map('buildListItem', $action['items']) : [];
            $doc->splice((int) $action['offset'], isset($action['length']) ? (int) $action['length'] : null, $replacement);
            break;
        case 'remove_block_by_selector':
            $doc->removeDeclarationBlockBySelector($action['selectors'], (bool) ($action['remove_all'] ?? false));
            break;
        case 'set_selectors':
            $blocks = $doc->getAllDeclarationBlocks();
            $blocks[(int) $action['block_index']]->setSelectors($action['selectors']);
            break;
        case 'remove_selector':
            $blocks = $doc->getAllDeclarationBlocks();
            $blocks[(int) $action['block_index']]->removeSelector((string) $action['selector']);
            break;
        case 'add_declaration':
            $blocks = $doc->getAllDeclarationBlocks();
            $block = $blocks[(int) $action['block_index']];
            $decl = buildDeclaration($action['declaration']);
            $sibling = null;
            if (isset($action['sibling_index'])) {
                $decls = $block->getDeclarations();
                $sibling = $decls[(int) $action['sibling_index']];
            }
            $block->addDeclaration($decl, $sibling);
            break;
        case 'remove_declaration_index':
            $blocks = $doc->getAllDeclarationBlocks();
            $block = $blocks[(int) $action['block_index']];
            $decls = $block->getDeclarations();
            $block->removeDeclaration($decls[(int) $action['decl_index']]);
            break;
        case 'remove_matching_declarations':
            $blocks = $doc->getAllDeclarationBlocks();
            $blocks[(int) $action['block_index']]->removeMatchingDeclarations((string) $action['pattern']);
            break;
        case 'remove_all_declarations':
            $blocks = $doc->getAllDeclarationBlocks();
            $blocks[(int) $action['block_index']]->removeAllDeclarations();
            break;
        case 'set_declarations':
            $blocks = $doc->getAllDeclarationBlocks();
            $decls = array_map('buildDeclaration', $action['declarations']);
            $blocks[(int) $action['block_index']]->setDeclarations($decls);
            break;
        case 'mutate_declaration':
            $blocks = $doc->getAllDeclarationBlocks();
            $decls = $blocks[(int) $action['block_index']]->getDeclarations();
            $decl = $decls[(int) $action['decl_index']];
            if (array_key_exists('property', $action)) {
                $decl->setPropertyName((string) $action['property']);
            }
            if (array_key_exists('value', $action)) {
                $decl->setValue($action['value'] === null ? null : buildValue($action['value']));
            }
            if (array_key_exists('add_value', $action)) {
                $decl->addValue(buildValue($action['add_value']), (string) ($action['add_value_type'] ?? ' '));
            }
            if (array_key_exists('important', $action)) {
                $decl->setIsImportant((bool) $action['important']);
            }
            if (array_key_exists('comments', $action)) {
                $decl->setComments(array_map(static fn (string $c): Comment => new Comment($c), $action['comments']));
            }
            break;
        case 'mutate_at_rule':
            $contents = array_values($doc->getContents());
            $item = $contents[(int) $action['index']];
            if ($item instanceof Charset && array_key_exists('charset', $action)) {
                $item->setCharset((string) $action['charset']);
            } elseif ($item instanceof Import && array_key_exists('url', $action)) {
                $item->setLocation(new URL(new CSSString((string) $action['url'])));
            } elseif ($item instanceof CSSNamespace) {
                if (array_key_exists('url', $action)) {
                    $item->setUrl(new URL(new CSSString((string) $action['url'])));
                }
                if (array_key_exists('prefix', $action)) {
                    $item->setPrefix((string) $action['prefix']);
                }
            } elseif ($item instanceof KeyFrame) {
                if (array_key_exists('vendor_keyframe', $action)) {
                    $item->setVendorKeyFrame((string) $action['vendor_keyframe']);
                }
                if (array_key_exists('animation_name', $action)) {
                    $item->setAnimationName((string) $action['animation_name']);
                }
            }
            break;
        case 'mutate_first_size':
            $values = $doc->getAllValues();
            foreach ($values as $v) {
                if ($v instanceof Size) {
                    if (array_key_exists('size', $action)) {
                        $v->setSize($action['size']);
                    }
                    if (array_key_exists('unit', $action)) {
                        $v->setUnit((string) $action['unit']);
                    }
                    break;
                }
            }
            break;
        case 'mutate_first_color':
            $values = $doc->getAllValues();
            foreach ($values as $v) {
                if ($v instanceof Color) {
                    $map = [];
                    foreach ($action['components'] as $pair) {
                        $map[$pair['key']] = buildValue($pair['value']);
                    }
                    $v->setColor($map);
                    break;
                }
            }
            break;
        case 'mutate_decl_color':
            $blocks = $doc->getAllDeclarationBlocks();
            $decls = $blocks[(int) $action['block_index']]->getDeclarations();
            $val = $decls[(int) $action['decl_index']]->getValue();
            if ($val instanceof Color) {
                $map = [];
                foreach ($action['components'] as $pair) {
                    $map[$pair['key']] = buildValue($pair['value']);
                }
                $val->setColor($map);
            }
            break;
        default:
            throw new RuntimeException("Unknown mutation action: {$kind}");
    }
}

$packages = [
    'sabberworm/php-css-parser' => InstalledVersions::getPrettyVersion('sabberworm/php-css-parser'),
];
ksort($packages);

$caseFiles = glob($casesDir . '/*.json');
if ($caseFiles === false) {
    throw new RuntimeException('Failed to read conformance/cases');
}
sort($caseFiles);

// Clean stale fixtures so removed groups don't linger.
foreach (glob($fixturesDir . '/*.json') ?: [] as $existing) {
    unlink($existing);
}

$totalCases = 0;

foreach ($caseFiles as $caseFile) {
    $group = basename($caseFile, '.json');
    $decoded = json_decode((string) file_get_contents($caseFile), true, 512, JSON_THROW_ON_ERROR);
    $results = [];

    foreach ($decoded['cases'] as $case) {
        $id = (string) $case['id'];
        $op = (string) $case['op'];
        $entry = $case;

        if ($op === 'parse') {
            $css = isset($case['css_base64'])
                ? base64_decode((string) $case['css_base64'], true)
                : (string) $case['css'];
            if (!is_string($css)) {
                throw new RuntimeException("Invalid css_base64 in case {$id}");
            }
            $settings = buildSettings($case['settings'] ?? []);
            $lineNumber = (int) ($case['line_number'] ?? 1);
            try {
                $parser = new Parser($css, $settings, $lineNumber);
                $doc = $parser->parse();
                $rendered = [
                    'default' => $doc->render(OutputFormat::create()),
                    'compact' => $doc->render(OutputFormat::createCompact()),
                    'pretty' => $doc->render(OutputFormat::createPretty()),
                ];
                $entry['out'] = [
                    'ok' => true,
                    'ast' => encodeListItem($doc),
                    'rendered' => $rendered,
                ];
            } catch (Throwable $e) {
                $entry['out'] = encodeError($e);
            }
        } elseif ($op === 'format') {
            $css = (string) $case['css'];
            $settings = buildSettings($case['settings'] ?? []);
            $fmt = buildOutputFormat($case['format'] ?? []);
            try {
                $doc = (new Parser($css, $settings))->parse();
                foreach ($case['mutations'] ?? [] as $action) {
                    applyMutation($doc, $action);
                }
                $entry['out'] = [
                    'ok' => true,
                    'rendered' => $doc->render($fmt),
                ];
            } catch (Throwable $e) {
                $entry['out'] = encodeError($e);
            }
        } elseif ($op === 'specificity') {
            SpecificityCalculator::clearCache();
            $mode = (string) ($case['mode'] ?? 'selector');
            if ($mode === 'selector') {
                $raw = (string) $case['selector'];
                $isKeyframe = (bool) ($case['keyframe'] ?? false);
                $valid = $isKeyframe ? KeyframeSelector::isValid($raw) : Selector::isValid($raw);
                try {
                    $sel = $isKeyframe ? new KeyframeSelector($raw) : new Selector($raw);
                    $entry['out'] = [
                        'ok' => true,
                        'is_valid' => $valid,
                        'specificity' => $sel->getSpecificity(),
                        'rendered' => $sel->render(OutputFormat::create()),
                        'selector' => encodeSelector($sel),
                    ];
                } catch (Throwable $e) {
                    $err = encodeError($e);
                    $err['is_valid'] = $valid;
                    $entry['out'] = $err;
                }
            } elseif ($mode === 'document_filter') {
                $css = (string) $case['css'];
                $search = $case['search'] ?? null;
                $doc = (new Parser($css, buildSettings($case['settings'] ?? [])))->parse();
                $selectors = $doc->getSelectorsBySpecificity($search);
                $entry['out'] = [
                    'ok' => true,
                    'selectors' => array_map(
                        static fn (Selector $s): array => [
                            'rendered' => $s->render(OutputFormat::create()),
                            'specificity' => $s->getSpecificity(),
                        ],
                        $selectors
                    ),
                ];
            } else {
                throw new RuntimeException("Unknown specificity mode: {$mode}");
            }
        } elseif ($op === 'query') {
            $css = (string) $case['css'];
            $doc = (new Parser($css, buildSettings($case['settings'] ?? [])))->parse();
            $query = (string) $case['query'];
            if ($query === 'all_declaration_blocks') {
                $blocks = $doc->getAllDeclarationBlocks();
                $entry['out'] = [
                    'ok' => true,
                    'blocks' => array_map(
                        static fn (DeclarationBlock $b): string => $b->render(OutputFormat::create()),
                        $blocks
                    ),
                ];
            } elseif ($query === 'all_rule_sets') {
                $sets = $doc->getAllRuleSets();
                $entry['out'] = [
                    'ok' => true,
                    'rule_sets' => array_map(
                        static fn (RuleSet $r): string => $r->render(OutputFormat::create()),
                        $sets
                    ),
                ];
            } elseif ($query === 'all_values') {
                $pattern = $case['pattern'] ?? null;
                $inFunc = (bool) ($case['search_in_function_arguments'] ?? false);
                $values = $doc->getAllValues(null, $pattern, $inFunc);
                $entry['out'] = [
                    'ok' => true,
                    'values' => array_map('encodeValue', $values),
                ];
            } elseif ($query === 'declarations') {
                $pattern = $case['pattern'] ?? null;
                $blockIndex = (int) ($case['block_index'] ?? 0);
                $block = $doc->getAllDeclarationBlocks()[$blockIndex];
                $assoc = [];
                foreach ($block->getDeclarationsAssociative($pattern) as $k => $d) {
                    $assoc[$k] = $d->render(OutputFormat::create());
                }
                $entry['out'] = [
                    'ok' => true,
                    'declarations' => array_map('encodeDeclaration', $block->getDeclarations($pattern)),
                    'associative' => $assoc,
                ];
            } else {
                throw new RuntimeException("Unknown query type: {$query}");
            }
        } elseif ($op === 'mutate') {
            $css = (string) $case['css'];
            $settings = buildSettings($case['settings'] ?? []);
            $fmt = buildOutputFormat($case['format'] ?? []);
            try {
                $doc = (new Parser($css, $settings))->parse();
                foreach ($case['mutations'] as $action) {
                    applyMutation($doc, $action);
                }
                $entry['out'] = [
                    'ok' => true,
                    'ast' => encodeListItem($doc),
                    'rendered' => $doc->render($fmt),
                ];
            } catch (Throwable $e) {
                $entry['out'] = encodeError($e);
            }
        } else {
            throw new RuntimeException("Unknown op: {$op}");
        }

        $results[] = $entry;
        ++$totalCases;
    }

    $fixture = [
        'format_version' => 1,
        'generated_by' => [
            'generator' => 'conformance/php/generate.php',
            'php' => PHP_VERSION,
            'packages' => $packages,
        ],
        'group' => $group,
        'cases' => $results,
    ];

    $json = json_encode(
        $fixture,
        JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_PRESERVE_ZERO_FRACTION | JSON_THROW_ON_ERROR
    );
    file_put_contents($fixturesDir . '/' . $group . '.json', $json . "\n");
}

fwrite(STDOUT, "Generated {$totalCases} fixture cases across " . count($caseFiles) . " groups.\n");
